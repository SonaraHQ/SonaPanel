//! The page: what it shows, and what it does when it is used.

use std::{
	collections::{BTreeMap, BTreeSet},
	sync::mpsc::{Receiver, Sender, channel},
	thread,
	time::{SystemTime, UNIX_EPOCH},
};

use eframe::{
	App,
	egui::{
		Align, CentralPanel, Color32, ColorImage, ComboBox, Context, CursorIcon, Frame, Id, Image, Key, Label, Layout, Margin, Modal, Panel as Side, Pos2,
		Rect, Response, RichText, Role, ScrollArea, Sense, Stroke, StrokeKind, TextWrapMode, TextureHandle, TextureOptions, Ui, WidgetInfo, pos2, vec2,
	},
	icon_data,
};
use serde_json::{Map, Value};
use ureq::{Agent, http::Method};

use super::{
	board::Board,
	metrics, theme,
	widgets::{self, Input, Mark, Tone},
};
use crate::{
	node::{
		self, Failure, Node, Store,
		config::{Config, Edits},
		stats::{Monitor, Stats},
	},
	text::{self, LANGUAGES, Text},
};

#[derive(Default)]
pub struct Session {
	pub config: Option<Config>,
	pub loading: bool,
	pub failure: Option<Failure>,
	pub edits: Edits,
	/// What this app sent: the node does not answer the secrets
	sent: Map<String, Value>,
	monitor: Monitor,
}

struct Notice {
	text: String,
	failed: bool,
}

#[derive(Default)]
struct Form {
	/// Empty for a new node
	id: String,
	name: String,
	url: String,
	password: String,
	config_password: String,
	failure: Option<Failure>,
	is_focused: bool,
}

struct Sending {
	nodes: usize,
	left: usize,
	failures: Vec<String>,
}

enum Request {
	Read,
	Change(Map<String, Value>),
	Reset,
}

enum Answer {
	Config {
		id: String,
		request: Request,
		result: Result<Config, Failure>,
	},
	Stats {
		id: String,
		result: Result<Stats, Failure>,
	},
}

/// What the page shows of the selected node
#[derive(Clone, Copy, PartialEq)]
enum Menu {
	Metrics,
	Config,
}

pub struct Panel {
	store: Store,
	agent: Agent,
	sender: Sender<Answer>,
	receiver: Receiver<Answer>,

	pub text: &'static Text,
	logo: TextureHandle,

	pub nodes: Vec<Node>,
	pub sessions: BTreeMap<String, Session>,
	pub selected: String,
	menu: Menu,
	open: BTreeSet<&'static str>,

	notice: Option<Notice>,
	form: Option<Form>,
	sending: Option<Sending>,
	/// The two first cards share the height of the first one
	card_height: f32,
}

impl Panel {
	pub fn new(context: &Context, store: Store) -> Self {
		theme::install(context);

		let logo =
			icon_data::from_png_bytes(theme::ICON).map_or_else(|_| ColorImage::example(), |icon| ColorImage::from_rgba_unmultiplied([128, 128], &icon.rgba));

		let (sender, receiver) = channel();

		let mut panel = Self {
			text: store.language().unwrap_or_else(text::of_the_pc),
			store,
			agent: node::agent(),
			sender,
			receiver,
			logo: context.load_texture("logo", logo, TextureOptions::LINEAR),
			nodes: Vec::new(),
			sessions: BTreeMap::new(),
			selected: String::new(),
			menu: Menu::Metrics,
			open: BTreeSet::new(),
			notice: None,
			form: None,
			sending: None,
			card_height: 0.0,
		};

		match panel.store.nodes() {
			Ok(nodes) => panel.nodes = nodes,
			Err(failure) => panel.fail(&failure),
		}

		panel.select_first();

		for node in panel.nodes.clone() {
			panel.ask(context, node, Request::Read);
		}

		panel
	}

	fn select_first(&mut self) {
		self.selected = self.nodes.first().map_or_default(|node| node.id.clone());
	}

	fn fail(&mut self, failure: &Failure) {
		self.notice = Some(Notice {
			text: failure.explain(self.text).to_owned(),
			failed: true,
		});
	}

	fn succeed(&mut self, text: String) {
		self.notice = Some(Notice { text, failed: false });
	}

	/// The answer comes back in `receive`, so the window never waits
	fn ask(&mut self, context: &Context, node: Node, request: Request) {
		if matches!(request, Request::Read) {
			let session = self.sessions.entry(node.id.clone()).or_default();
			session.loading = true;
			session.monitor.ask_now();
		}

		let (agent, sender, context) = (self.agent.clone(), self.sender.clone(), context.clone());

		thread::spawn(move || {
			let result = match &request {
				Request::Read => node::ask(&agent, &node, Method::GET, None),
				Request::Change(changes) => node::ask(&agent, &node, Method::PATCH, Some(changes)),
				Request::Reset => node::ask(&agent, &node, Method::DELETE, None),
			};

			// The window can be closed before the node answers
			if sender.send(Answer::Config { id: node.id, request, result }).is_ok() {
				context.request_repaint();
			}
		});
	}

	/// The nodes whose turn has come, even while the window is hidden
	fn ask_stats(&mut self, context: &Context) {
		for node in &self.nodes {
			let Some(left) = self.sessions.get_mut(&node.id).and_then(|session| session.monitor.wait()) else {
				continue;
			};

			if !left.is_zero() {
				context.request_repaint_after(left);
				continue;
			}

			let (agent, sender, context, node) = (self.agent.clone(), self.sender.clone(), context.clone(), node.clone());

			thread::spawn(move || {
				let result = node::ask_stats(&agent, &node);

				if sender.send(Answer::Stats { id: node.id, result }).is_ok() {
					context.request_repaint();
				}
			});
		}
	}

	fn receive(&mut self) {
		while let Ok(answer) = self.receiver.try_recv() {
			let (id, request, result) = match answer {
				Answer::Config { id, request, result } => (id, request, result),
				Answer::Stats { id, result } => {
					if let Some(session) = self.sessions.get_mut(&id) {
						session.monitor.receive(result);
					}
					continue;
				}
			};

			let name = self.nodes.iter().find(|node| node.id == id).map(|node| node.name.clone());

			// The node can be removed before it answers
			let (Some(name), Some(session)) = (name, self.sessions.get_mut(&id)) else {
				self.finish_sending(None);
				continue;
			};

			match (request, result) {
				(Request::Read, result) => {
					session.loading = false;
					(session.config, session.failure) = match result {
						Ok(config) => (Some(config), None),
						Err(failure) => (None, Some(failure)),
					};
				}
				(Request::Change(changes), Ok(config)) => {
					session.config = Some(config);
					session.edits.retain(|name, _| !changes.contains_key(name));
					session.sent.extend(changes);
					self.finish_sending(None);
				}
				(Request::Change(_), Err(failure)) => {
					let failure = format!("{name}: {}", failure.explain(self.text));
					self.finish_sending(Some(failure));
				}
				(Request::Reset, Ok(config)) => {
					session.config = Some(config);
					session.edits.clear();
					session.sent.clear();
					self.succeed(self.text.is_back.to_owned());
				}
				(Request::Reset, Err(failure)) => self.fail(&failure),
			}
		}
	}

	fn finish_sending(&mut self, failure: Option<String>) {
		let Some(sending) = &mut self.sending else { return };

		sending.left -= 1;
		sending.failures.extend(failure);

		if sending.left > 0 {
			return;
		}

		self.notice = Some(if sending.failures.is_empty() {
			let text = if sending.nodes == 1 {
				self.text.applied.to_owned()
			} else {
				(self.text.applied_to_all)(sending.nodes)
			};
			Notice { text, failed: false }
		} else {
			Notice {
				text: sending.failures.join("\n"),
				failed: true,
			}
		});

		self.sending = None;
	}

	fn apply(&mut self, context: &Context, nodes: Vec<Node>, changes: &Map<String, Value>) {
		self.notice = None;
		self.sending = Some(Sending {
			nodes: nodes.len(),
			left: nodes.len(),
			failures: Vec::new(),
		});

		for node in nodes {
			self.ask(context, node, Request::Change(changes.clone()));
		}
	}

	pub fn show(&mut self, ui: &mut Ui) {
		let side = Side::left("nodes")
			.exact_size(224.0)
			.resizable(false)
			.show_separator_line(false)
			.frame(Frame::new().fill(theme::SIDE).inner_margin(Margin {
				left: 12,
				right: 12,
				top: 20,
				bottom: 12,
			}))
			.show(ui, |ui| self.side(ui));

		let edge = side.response.rect;
		ui.painter().vline(edge.right() - 0.5, edge.y_range(), theme::HAIRLINE);

		let selected = self.nodes.iter().find(|node| node.id == self.selected).cloned();

		if let Some(node) = &selected {
			self.footer(ui, node);
		}

		CentralPanel::default().frame(Frame::new().fill(theme::BACKGROUND)).show(ui, |ui| {
			// Each node keeps its own place in each menu
			ScrollArea::vertical()
				.id_salt((&self.selected, self.menu == Menu::Config))
				.auto_shrink(false)
				.show(ui, |ui| {
					Frame::new().inner_margin(Margin::symmetric(32, 24)).show(ui, |ui| {
						ui.spacing_mut().item_spacing.y = 16.0;

						match &selected {
							Some(node) => self.page(ui, node),
							None => self.welcome(ui),
						}
					});
				});
		});

		self.dialog(ui.ctx());
		widgets::focus_ring(ui.ctx());
	}

	fn side(&mut self, ui: &mut Ui) {
		ui.horizontal(|ui| {
			ui.add_space(6.0);
			ui.add(Image::new(&self.logo).fit_to_exact_size(vec2(28.0, 28.0)));
			ui.label(theme::styled("SonaPanel", 16.0, 600.0, 120.0));
		});

		Side::bottom("language")
			.frame(Frame::new().inner_margin(Margin { top: 12, ..Margin::ZERO }))
			.show_separator_line(false)
			.show(ui, |ui| {
				let add = ui.scope(|ui| {
					ui.with_layout(Layout::top_down_justified(Align::Center), |ui| {
						widgets::button(ui, self.text.add_node, Tone::Plain)
					})
					.inner
				});

				if add.inner.clicked() {
					self.form = Some(Form::default());
				}

				let list = ComboBox::from_id_salt("language")
					.width(ui.available_width())
					.height(320.0)
					.selected_text(RichText::new(self.text.name).size(theme::BODY))
					.show_ui(ui, |ui| {
						ui.spacing_mut().item_spacing.y = 2.0;
						ui.visuals_mut().selection.bg_fill = theme::RAISED_HIGH;

						for (code, text) in LANGUAGES {
							if ui
								.selectable_label(text.name == self.text.name, RichText::new(text.name).size(theme::BODY))
								.clicked()
							{
								self.text = text;
								self.notice = None;

								if let Err(failure) = self.store.set_language(code) {
									self.fail(&failure);
								}
							}
						}
					});

				list.response.accessible_name(self.text.language);
			});

		// Without a node, the page only says how to add one
		if self.nodes.is_empty() {
			return;
		}

		ui.add_space(16.0);
		ui.scope(|ui| {
			ui.spacing_mut().item_spacing.y = 2.0;

			for (menu, label) in [(Menu::Metrics, self.text.metrics), (Menu::Config, self.text.config)] {
				let is_selected = menu == self.menu;
				let (rect, response) = side_row(ui, label, 36.0, is_selected);

				let color = if is_selected || response.hovered() { theme::TEXT } else { theme::SECOND };
				menu_icon(ui, menu, pos2(rect.left() + 20.0, rect.center().y), color);

				let place = rect.with_min_x(rect.left() + 40.0);
				widgets::over(ui, place, Layout::left_to_right(Align::Center), |ui| {
					ui.add(Label::new(theme::medium(label, theme::BODY).color(color)).sense(Sense::empty()))
				});

				if response.clicked() {
					self.menu = menu;
					self.notice = None;
				}
			}
		});

		ui.add_space(16.0);
		ui.horizontal(|ui| {
			ui.add_space(10.0);
			ui.label(theme::medium(self.text.nodes, theme::TINY).color(theme::MUTED));
		});

		ScrollArea::vertical().show(ui, |ui| {
			ui.spacing_mut().item_spacing.y = 2.0;

			for node in &self.nodes {
				let session = self.sessions.get(&node.id);

				if node_row(ui, node, session, node.id == self.selected, self.text).clicked() {
					self.selected.clone_from(&node.id);
					self.notice = None;
				}
			}
		});
	}

	fn welcome(&mut self, ui: &mut Ui) {
		ui.add_space((ui.available_height() / 2.0 - 160.0).max(0.0));

		ui.vertical_centered(|ui| {
			ui.set_max_width(400.0);
			ui.add(Image::new(&self.logo).fit_to_exact_size(vec2(80.0, 80.0)));
			ui.label(theme::styled(self.text.first_node, 26.0, 600.0, 116.0));
			widgets::paragraph(ui, theme::body(self.text.first_node_help, theme::SECOND));

			if let Some(notice) = &self.notice {
				notice_line(ui, notice);
			}

			if widgets::button(ui, self.text.add_node, Tone::Primary).clicked() {
				self.form = Some(Form::default());
			}
		});
	}

	fn page(&mut self, ui: &mut Ui, node: &Node) {
		self.title(ui, node);

		let Some(session) = self.sessions.get_mut(&node.id) else { return };

		if self.menu == Menu::Metrics {
			metrics::show(ui, &session.monitor, self.text);
			return;
		}

		let Some(config) = &session.config else {
			widgets::card().show(ui, |ui| {
				ui.set_width(ui.available_width().min(494.0));

				match &session.failure {
					Some(failure) if !session.loading => {
						ui.label(theme::heading(self.text.unreadable));
						widgets::paragraph(ui, theme::body(failure.explain(self.text), theme::SECOND));
					}
					_ => {
						ui.label(theme::body(self.text.reading, theme::SECOND));
					}
				}
			});
			return;
		};

		if !config.changed.is_empty() {
			widgets::paragraph(ui, theme::small((self.text.different)(&config.changed.join(", ")), theme::SECOND));
		}

		let mut board = Board {
			config,
			edits: &mut session.edits,
			text: self.text,
		};

		let height = board.pair(ui, self.card_height);
		if (height - self.card_height).abs() > 0.5 {
			self.card_height = height;
			ui.ctx().request_discard("the two cards share a new height");
		}

		board.sources(ui, &mut self.open);
	}

	fn title(&mut self, ui: &mut Ui, node: &Node) {
		let session = self.sessions.get(&node.id);
		let is_loading = session.is_some_and(|session| session.loading);
		let is_changed = self.menu == Menu::Config
			&& session
				.and_then(|session| session.config.as_ref())
				.is_some_and(|config| !config.changed.is_empty());

		let mut labels = vec![self.text.refresh, self.text.edit_node];
		if is_changed {
			labels.splice(0..0, [self.text.copy_yaml, self.text.back_to_yaml]);
		}

		let name = theme::styled(node.name.as_str(), 26.0, 600.0, 116.0);
		let url = theme::body(&node.url, theme::SECOND);
		let buttons = labels.iter().map(|label| widgets::button_width(ui, label) + 8.0).sum::<f32>() - 8.0;
		let wanted = widgets::text_width(ui, name.clone()).max(widgets::text_width(ui, url.clone())) + 32.0 + buttons;

		let words = |ui: &mut Ui| {
			ui.vertical(|ui| {
				ui.spacing_mut().item_spacing.y = 4.0;
				widgets::paragraph(ui, name);
				ui.add(Label::new(url).wrap().selectable(true));
			});
		};

		let mut clicked = None;
		let mut show_buttons = |ui: &mut Ui| {
			for label in &labels {
				if widgets::button_width(ui, label) > ui.available_size_before_wrap().x {
					ui.end_row();
				}

				let enabled = !(is_loading && *label == self.text.refresh);
				if ui.add_enabled_ui(enabled, |ui| widgets::button(ui, label, Tone::Plain)).inner.clicked() {
					clicked = Some(*label);
				}
			}
		};

		if wanted <= ui.available_width() {
			ui.horizontal(|ui| {
				words(ui);
				ui.add_space(ui.available_width() - buttons);
				show_buttons(ui);
			});
		} else {
			words(ui);
			ui.horizontal_wrapped(show_buttons);
		}

		let Some(clicked) = clicked else { return };

		if clicked == self.text.refresh {
			self.ask(ui.ctx(), node.clone(), Request::Read);
		} else if clicked == self.text.back_to_yaml {
			self.ask(ui.ctx(), node.clone(), Request::Reset);
		} else if clicked == self.text.edit_node {
			self.form = Some(Form {
				id: node.id.clone(),
				name: node.name.clone(),
				url: node.url.clone(),
				..Form::default()
			});
		} else if let Some((config, sent)) = self.sessions.get(&node.id).and_then(|session| Some((session.config.as_ref()?, &session.sent))) {
			ui.ctx().copy_text(config.yaml(sent, self.text.hidden_in_yaml));
			self.succeed(self.text.copied.to_owned());
		}
	}

	/// Always in sight: the answer of the node comes where the button was
	fn footer(&mut self, ui: &mut Ui, node: &Node) {
		let edits = match self.menu {
			Menu::Metrics => 0,
			Menu::Config => self.sessions.get(&node.id).map_or(0, |session| session.edits.len()),
		};
		if edits == 0 && self.notice.is_none() {
			return;
		}

		Side::bottom("answer")
			.show_separator_line(false)
			.frame(Frame::new().fill(theme::BACKGROUND).inner_margin(Margin {
				left: 32,
				right: 44,
				top: 8,
				bottom: 16,
			}))
			.show(ui, |ui| {
				if let Some(notice) = &self.notice {
					Frame::new()
						.fill(theme::RAISED)
						.stroke(theme::HAIRLINE)
						.corner_radius(theme::RADIUS_CONTROL)
						.inner_margin(Margin::symmetric(16, 10))
						.show(ui, |ui| {
							ui.set_width(ui.available_width());
							notice_line(ui, notice);
						});
				}

				if edits > 0 {
					Frame::new()
						.fill(theme::RAISED)
						.stroke(Stroke::new(1.0, theme::VIOLET))
						.corner_radius(theme::RADIUS)
						.inner_margin(Margin {
							left: 24,
							right: 12,
							top: 12,
							bottom: 12,
						})
						.show(ui, |ui| self.apply_bar(ui, node, edits));
				}
			});
	}

	fn apply_bar(&mut self, ui: &mut Ui, node: &Node, edits: usize) {
		let Some(session) = self.sessions.get(&node.id) else { return };

		// Without its config, the app does not know the type of a setting
		let changes = session.config.as_ref().and_then(|config| config.changes(&session.edits));
		let can_send = self.sending.is_none() && changes.is_some();

		let readable: Vec<Node> = self
			.nodes
			.iter()
			.filter(|node| self.sessions.get(&node.id).is_some_and(|session| session.config.is_some()))
			.cloned()
			.collect();

		let summary = theme::medium((self.text.changes_to_apply)(edits), theme::BODY);
		let to_all = (readable.len() > 1).then(|| (self.text.apply_to_all)(readable.len()));
		let to_one = (self.text.apply_to)(&node.name);

		let others = widgets::button_width(ui, self.text.discard) + to_all.as_ref().map_or(0.0, |label| widgets::button_width(ui, label) + 8.0) + 8.0;
		let wanted = widgets::text_width(ui, summary.clone()) + 16.0 + others + widgets::button_width(ui, &to_one);

		let mut targets = None;
		let mut is_discarded = false;

		let mut buttons = |ui: &mut Ui| {
			ui.add_enabled_ui(can_send, |ui| {
				ui.set_max_width(ui.available_width() - others);
				ui.style_mut().wrap_mode = Some(TextWrapMode::Truncate);
				if widgets::button(ui, &to_one, Tone::Primary).clicked() {
					targets = Some(vec![node.clone()]);
				}
			});

			if let Some(label) = &to_all
				&& ui.add_enabled_ui(can_send, |ui| widgets::button(ui, label, Tone::Plain)).inner.clicked()
			{
				targets = Some(readable.clone());
			}

			is_discarded = widgets::button(ui, self.text.discard, Tone::Plain).clicked();
		};

		if wanted <= ui.available_width() {
			ui.horizontal(|ui| {
				ui.label(summary);
				widgets::from_the_right(ui, theme::CONTROL_HEIGHT, &mut buttons);
			});
		} else {
			ui.label(summary);
			widgets::from_the_right(ui, theme::CONTROL_HEIGHT, &mut buttons);
		}

		if is_discarded && let Some(session) = self.sessions.get_mut(&node.id) {
			session.edits.clear();
		}

		if let (Some(targets), Some(changes)) = (targets, changes) {
			self.apply(ui.ctx(), targets, &changes);
		}
	}

	fn dialog(&mut self, context: &Context) {
		let Some(form) = &mut self.form else { return };

		let is_new = form.id.is_empty();
		let text = self.text;
		let mut action = None;

		let modal = Modal::new(Id::unique("node"))
			.backdrop_color(Color32::from_black_alpha(153))
			.frame(
				Frame::new()
					.fill(theme::RAISED)
					.stroke(theme::HAIRLINE)
					.corner_radius(theme::RADIUS)
					.inner_margin(Margin::same(24)),
			)
			.show(context, |ui| {
				ui.set_width(382.0);
				ui.spacing_mut().item_spacing.y = 16.0;
				ui.label(theme::heading(if is_new { text.add_node } else { text.edit_node }));

				let unchanged = |new: &'static str| if is_new { new } else { text.unchanged };

				let name = form_field(ui, text.node_name, "Lavalink 1", false, &mut form.name);
				form_field(ui, text.address, "http://localhost:2333", false, &mut form.url);
				form_field(ui, text.node_password, unchanged("lavalink.server.password"), true, &mut form.password);
				form_field(
					ui,
					&if is_new {
						format!("{} ({})", text.config_password, text.optional)
					} else {
						text.config_password.to_owned()
					},
					unchanged("plugins.sonara.configPassword"),
					true,
					&mut form.config_password,
				);

				// egui takes the focus back while the dialog is not on top yet
				if !form.is_focused {
					name.request_focus();
					form.is_focused = context.memory(|memory| memory.top_modal_layer() == Some(ui.layer_id()));
				}

				widgets::paragraph(ui, theme::small(text.password_note, theme::MUTED));

				if let Some(failure) = &form.failure {
					ui.horizontal_top(|ui| {
						widgets::lamp(ui, theme::BAD);
						widgets::paragraph(ui, theme::body(failure.explain(text), theme::TEXT));
					});
				}

				// The Enter key that opened the dialog does not save it
				let is_typed = form.is_focused && ui.input(|input| input.key_pressed(Key::Enter));

				let is_filled = !form.name.trim().is_empty() && !form.url.trim().is_empty() && (!is_new || !form.password.is_empty());

				ui.horizontal(|ui| {
					if !is_new && widgets::button(ui, text.remove, Tone::Danger).clicked() {
						action = Some(Action::Remove);
					}

					widgets::from_the_right(ui, theme::CONTROL_HEIGHT, |ui| {
						let label = if is_new { text.add } else { text.save };
						let save = ui.add_enabled_ui(is_filled, |ui| widgets::button(ui, label, Tone::Primary)).inner;

						if save.clicked() || is_typed && is_filled && action.is_none() {
							action = Some(Action::Save);
						}

						if widgets::button(ui, text.cancel, Tone::Plain).clicked() {
							action = Some(Action::Close);
						}
					});
				});
			});

		if modal.should_close() {
			action = Some(Action::Close);
		}

		match action {
			None => {}
			Some(Action::Close) => self.form = None,
			Some(Action::Save) => self.save_node(context),
			Some(Action::Remove) => self.remove_node(),
		}
	}

	fn save_node(&mut self, context: &Context) {
		let Some(form) = &mut self.form else { return };

		let id = if form.id.is_empty() { new_id() } else { form.id.clone() };

		let saved = node::address(&form.url).and_then(|url| {
			let node = Node {
				id: id.clone(),
				name: form.name.trim().to_owned(),
				url,
			};
			let nodes = self.store.save(node.clone(), &form.password, &form.config_password)?;
			Ok((nodes, node))
		});

		match saved {
			Ok((nodes, node)) => {
				let is_moved = self.nodes.iter().any(|known| known.id == id && known.url != node.url);
				if is_moved && let Some(session) = self.sessions.get_mut(&id) {
					session.monitor = Monitor::default();
				}

				self.nodes = nodes;
				self.selected = id;
				self.notice = None;
				self.form = None;
				self.ask(context, node, Request::Read);
			}
			Err(failure) => form.failure = Some(failure),
		}
	}

	fn remove_node(&mut self) {
		let Some(form) = &mut self.form else { return };

		match self.store.remove(&form.id) {
			Ok(nodes) => {
				self.sessions.remove(&form.id);
				self.nodes = nodes;
				self.notice = None;
				self.form = None;
				self.select_first();
			}
			Err(failure) => form.failure = Some(failure),
		}
	}
}

impl App for Panel {
	fn logic(&mut self, context: &Context, _frame: &mut eframe::Frame) {
		self.receive();
		self.ask_stats(context);
	}

	fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
		self.show(ui);
	}
}

enum Action {
	Save,
	Remove,
	Close,
}

/// Two nodes are never added in the same nanosecond
fn new_id() -> String {
	SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos().to_string()
}

/// A line of the side that can be selected, with nothing written on it yet
fn side_row(ui: &mut Ui, label: &str, height: f32, is_selected: bool) -> (Rect, Response) {
	let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
	response.widget_info(|| WidgetInfo::selected(Role::Button, true, is_selected, label));

	if is_selected {
		ui.painter()
			.rect(rect, theme::RADIUS_CONTROL, theme::RAISED, theme::HAIRLINE, StrokeKind::Inside);
	} else if response.hovered() {
		ui.painter().rect_filled(rect, theme::RADIUS_CONTROL, theme::CARD);
	}

	(rect, response.on_hover_cursor(CursorIcon::PointingHand))
}

/// Three levels for the metrics, two sliders for the config
fn menu_icon(ui: &Ui, menu: Menu, center: Pos2, color: Color32) {
	let painter = ui.painter();
	let stroke = Stroke::new(1.5, color);

	match menu {
		Menu::Metrics => {
			for (x, height) in [(-5.0, 6.0), (0.0, 12.0), (5.0, 9.0)] {
				painter.vline(center.x + x, center.y + 6.0 - height..=center.y + 6.0, stroke);
			}
		}
		Menu::Config => {
			for (y, knob) in [(-4.0, 3.0), (4.0, -3.0)] {
				painter.hline(center.x - 7.0..=center.x + 7.0, center.y + y, stroke);
				painter.circle(center + vec2(knob, y), 2.0, theme::SIDE, stroke);
			}
		}
	}
}

fn node_row(ui: &mut Ui, node: &Node, session: Option<&Session>, is_selected: bool, text: &Text) -> Response {
	let (rect, response) = side_row(ui, &node.name, 52.0, is_selected);
	let is_lit = is_selected || response.hovered();

	let monitor = session.map(|session| &session.monitor);
	let stats = monitor.and_then(Monitor::now);

	let color = match (stats, session.and_then(|session| session.failure.as_ref())) {
		// These two only have no settings to show
		(Some(_), None | Some(Failure::NoConfigPassword | Failure::NoSonaraSrc)) => theme::GOOD,
		(Some(_), Some(_)) => theme::WARNING,
		(None, _) if monitor.is_some_and(|monitor| monitor.failure.is_some()) => theme::BAD,
		(None, _) => theme::RAISED_HIGH,
	};

	// The last hour in four moments, as the levels of a mixing desk: flat when nothing plays
	let samples = monitor.filter(|_| stats.is_some()).map(|monitor| &monitor.samples);
	let playing = |back: usize| {
		samples
			.and_then(|samples| samples.iter().rev().nth(back * samples.len() / 4))
			.map_or(0.0, |(_, stats)| stats.playing_players)
	};
	let highest = samples.into_iter().flatten().map(|(_, stats)| stats.playing_players).fold(1.0, f32::max);

	for (back, x) in [(3, 11.0), (2, 16.0), (1, 21.0), (0, 26.0)] {
		let height = 3.0 + 13.0 * playing(back) / highest;
		let bar = Rect::from_min_size(pos2(rect.left() + x, rect.center().y + 8.0 - height), vec2(3.0, height));
		ui.painter().rect_filled(bar, 1.0, color);
	}

	let edits = session.map_or(0, |session| session.edits.len());
	let mut right = rect.right() - 10.0;

	let color = if is_lit { theme::TEXT } else { theme::SECOND };
	let name = theme::medium(node.name.as_str(), theme::BODY).color(color);
	let mut line = rect.y_range();

	if let Some(stats) = stats {
		let playing = (text.node_playing)(&metrics::number(text, stats.playing_players));
		let load = format!("CPU {}", metrics::percent(text, stats.cpu.lavalink_load));
		let below = Rect::from_x_y_ranges(rect.left() + 40.0..=right, rect.center().y..=rect.bottom() - 6.0);
		line.max = rect.center().y;
		line.min += 6.0;

		for (words, layout) in [(load, Layout::right_to_left(Align::Center)), (playing, Layout::left_to_right(Align::Center))] {
			let words = theme::small(words, theme::MUTED).size(theme::TINY);
			widgets::over(ui, below, layout, |ui| ui.add(Label::new(words).truncate().sense(Sense::empty())));
		}
	}

	if edits > 0 {
		widgets::count_ending_at(ui, right, line.center(), edits.to_string());
		right -= 34.0;
	}

	let place = Rect::from_x_y_ranges(rect.left() + 40.0..=right, line);

	widgets::over(ui, place, Layout::left_to_right(Align::Center), |ui| {
		ui.add(Label::new(name).truncate().sense(Sense::empty()))
	});

	response
}

fn notice_line(ui: &mut Ui, notice: &Notice) {
	ui.horizontal_top(|ui| {
		widgets::lamp(ui, if notice.failed { theme::BAD } else { theme::GOOD });
		ui.add(Label::new(theme::body(notice.text.as_str(), theme::TEXT)).wrap().selectable(true));
	});
}

fn form_field(ui: &mut Ui, label: &str, hint: &str, password: bool, value: &mut String) -> Response {
	ui.vertical(|ui| {
		ui.spacing_mut().item_spacing.y = 6.0;
		let label = ui.label(theme::small(label, theme::SECOND));

		Input {
			id: label.id.with("input"),
			hint,
			mark: Mark::None,
			enabled: true,
			password,
			width: f32::INFINITY,
			list_height: None,
		}
		.show(ui, value)
		.labelled_by(label.id)
	})
	.inner
}

#[cfg(test)]
mod tests {
	use std::{env, process};

	use eframe::egui::{OutputCommand, accesskit::Role as AccessRole};
	use egui_kittest::{Harness, kittest::Queryable};
	use serde_json::json;

	use super::*;

	/// The app with one node that has answered, away from the nodes of the user
	fn app(name: &str) -> Result<Harness<'static, Panel>, serde_json::Error> {
		let folder = env::temp_dir().join(format!("sonapanel-{name}-{}", process::id()));

		let config = serde_json::from_value(json!({
			"settings": { "sources.deezer": true, "lyricsSources.deezer": false, "sonameta.url": "https://old", "deezer.formats": ["FLAC"] },
			"secrets": { "sonameta.key": true, "deezer.arl": false },
			"fileOnly": [],
			"changed": [],
		}))?;

		let mut app = Harness::builder()
			.with_size(vec2(1180.0, 800.0))
			.build_eframe(|creation| Panel::new(&creation.egui_ctx, Store::at(folder)));

		let panel = app.state_mut();
		panel.text = text::known("en").unwrap_or(panel.text);
		panel.selected = "1".to_owned();
		panel.menu = Menu::Config;
		panel.nodes.push(Node {
			id: "1".to_owned(),
			name: "Lavalink 1".to_owned(),
			url: "http://localhost:2333".to_owned(),
		});
		panel.sessions.insert(
			"1".to_owned(),
			Session {
				config: Some(config),
				..Session::default()
			},
		);

		app.run();
		Ok(app)
	}

	#[test]
	fn a_switch_turned_back_is_not_a_change() -> Result<(), serde_json::Error> {
		let mut app = app("switch")?;

		app.get_by_label("Deezer: Music").click();
		app.run();
		app.get_by_label("Changes to apply: 1");

		app.get_by_label("Deezer: Music").click();
		app.run();
		assert!(app.query_by_label("Changes to apply: 1").is_none());

		Ok(())
	}

	#[test]
	fn a_new_address_tells_which_key_is_forgotten() -> Result<(), serde_json::Error> {
		let mut app = app("address")?;

		app.get_by_role_and_label(AccessRole::TextInput, "Address").focus();
		app.run();
		app.get_by_role_and_label(AccessRole::TextInput, "Address").type_text("er");
		app.run();

		assert!(app.query_by_label_contains("the node forgets").is_some());
		Ok(())
	}

	#[test]
	fn closing_the_dialog_forgets_what_was_typed() -> Result<(), serde_json::Error> {
		let mut app = app("dialog")?;

		app.get_by_label("Edit node").click();
		app.run();
		app.get_by_role_and_label(AccessRole::PasswordInput, "Node password").focus();
		app.run();
		app.get_by_role_and_label(AccessRole::PasswordInput, "Node password").type_text("secret");
		app.run();
		assert!(app.state().form.as_ref().is_some_and(|form| form.password == "secret"));

		app.key_press(Key::Escape);
		app.run();
		assert!(app.state().form.is_none());

		app.get_by_label("Edit node").click();
		app.run();
		assert!(app.state().form.as_ref().is_some_and(|form| form.password.is_empty()));

		Ok(())
	}

	#[test]
	fn the_enter_key_that_opens_the_dialog_does_not_close_it() -> Result<(), serde_json::Error> {
		let mut app = app("enter")?;

		app.get_by_label("Edit node").focus();
		app.run();
		app.key_press(Key::Enter);
		app.run();

		assert!(app.state().form.is_some());
		Ok(())
	}

	#[test]
	fn the_copied_lines_hold_the_changes() -> Result<(), serde_json::Error> {
		let mut app = app("copy")?;

		if let Some(config) = app.state_mut().sessions.get_mut("1").and_then(|session| session.config.as_mut()) {
			config.changed = vec!["deezer.formats".to_owned(), "deezer.arl".to_owned()];
		}

		app.run();
		app.get_by_label("Copy for application.yml").click();

		let mut copied = String::new();
		for _ in 0..4 {
			app.step();
			for command in &app.output().platform_output.commands {
				if let OutputCommand::CopyText(text) = command {
					copied.clone_from(text);
				}
			}
		}

		assert_eq!(copied, "plugins:\n  sonara:\n    deezer:\n      arl: \"\"\n      formats: [\"FLAC\"]\n");
		Ok(())
	}
}
