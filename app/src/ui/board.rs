//! The settings of a node, as cards.

use std::collections::BTreeSet;

use eframe::egui::{
	Align, Color32, CursorIcon, Direction, Frame, Id, Layout, Margin, Rect, Response, Role, Sense, Stroke, TextStyle, Ui, WidgetInfo, WidgetText, pos2, vec2,
};

use super::{
	theme,
	widgets::{self, Input, Mark, Tone},
};
use crate::{
	node::{
		config::{Config, Edit, Edits, Kind},
		fields::{self, SERVICES, Service},
	},
	text::Text,
};

const SWITCH_COLUMN: f32 = 72.0;
const ROW_HEIGHT: f32 = 44.0;
const INSET: f32 = 24.0;

/// The settings of a node that answered
pub struct Board<'a> {
	pub config: &'a Config,
	pub edits: &'a mut Edits,
	pub text: &'static Text,
}

impl<'a> Board<'a> {
	/// The two first cards, side by side when they fit. Returns the height of the first one
	pub fn pair(&mut self, ui: &mut Ui, height: f32) -> f32 {
		let available = ui.available_width();
		let is_wide = available >= 784.0;
		let width = if is_wide { (available - 16.0) / 2.0 } else { available };
		let layout = if is_wide {
			Layout::left_to_right(Align::Min)
		} else {
			Layout::top_down(Align::Min)
		};

		ui.with_layout(layout, |ui| {
			ui.spacing_mut().item_spacing.x = 16.0;

			let first = card_of_width(ui, width, |ui| {
				ui.label(theme::heading("SonaMeta"));

				for name in ["sonameta.url", "sonameta.key", "sonameta.sources"] {
					self.field(ui, name, None);
				}
			});

			card_of_width(ui, width, |ui| {
				ui.label(theme::heading(self.text.sound));

				let label = ui.label(theme::small(self.text.search_order, theme::SECOND));
				let hint = theme::small(self.text.search_order_hint, theme::MUTED);
				let hint_height = widgets::text_height(ui, hint.clone(), ui.available_width());

				// The list takes the height of the card next to it
				ui.spacing_mut().item_spacing.y = 6.0;
				ui.add_space(-10.0);
				let above = ui.cursor().top() - first.top();
				let list_height = if is_wide { (height - above - hint_height - 31.0).max(80.0) } else { 104.0 };

				self.control(ui, "providers", self.text.search_order, f32::INFINITY, list_height)
					.labelled_by(label.id);
				widgets::paragraph(ui, hint);
			});

			first.height()
		})
		.inner
	}

	pub fn sources(&mut self, ui: &mut Ui, open: &mut BTreeSet<&'static str>) {
		let is_off = |service: &Service| {
			[service.music, service.lyrics]
				.iter()
				.all(|name| name.is_empty() || self.config.is_file_only(name))
		};
		let (off, on): (Vec<_>, Vec<_>) = SERVICES.iter().partition(|service| is_off(service));

		widgets::card()
			.inner_margin(Margin {
				left: 0,
				right: 0,
				top: 20,
				bottom: 8,
			})
			.show(ui, |ui| {
				ui.set_width(ui.available_width());
				ui.spacing_mut().item_spacing.y = 0.0;

				let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
				let title = Rect::from_min_size(rect.min + vec2(INSET, 0.0), vec2(rect.width(), 21.0));
				widgets::over(ui, title, Layout::left_to_right(Align::Center), |ui| {
					ui.label(theme::heading(self.text.sources))
				});

				for (column, label) in [(1.0, self.text.music), (0.0, self.text.lyrics)] {
					let mut place = switch_place(rect, column);
					place.set_height(21.0);
					widgets::over(ui, place, Layout::centered_and_justified(Direction::TopDown), |ui| {
						ui.label(theme::small(label, theme::MUTED))
					});
				}

				for service in on {
					self.strip(ui, service, open);
				}

				if off.is_empty() {
					return;
				}

				let label = (self.text.sources_off)(off.len());
				let is_open = open.contains("off");
				let (_, row) = row(ui, &label, theme::SECOND, Some(is_open));
				if row.clicked() {
					flip(open, "off");
				}

				if is_open {
					Frame::new()
						.inner_margin(Margin {
							left: 24,
							right: 24,
							top: 0,
							bottom: 16,
						})
						.show(ui, |ui| widgets::paragraph(ui, theme::small(self.text.sources_off_note, theme::MUTED)));

					for service in off {
						let (rect, _) = self::row(ui, service.title, theme::MUTED, None);
						self.switches(ui, rect, service);
					}
				}
			});
	}

	fn strip(&mut self, ui: &mut Ui, service: &'static Service, open: &mut BTreeSet<&'static str>) {
		let names = self.names(service);
		let is_open = open.contains(service.id);
		let (rect, response) = row(ui, service.title, theme::TEXT, (!names.is_empty()).then_some(is_open));

		if response.clicked() && !names.is_empty() {
			flip(open, service.id);
		}

		let edits = names
			.iter()
			.copied()
			.chain([service.music, service.lyrics])
			.filter(|name| self.edits.contains_key(*name))
			.count();
		if edits > 0 {
			widgets::count_ending_at(ui, switch_place(rect, 1.0).left() - 12.0, rect.center().y, (self.text.to_apply)(edits));
		}

		self.switches(ui, rect, service);

		if is_open && !names.is_empty() {
			Frame::new()
				.inner_margin(Margin {
					left: 24,
					right: 24,
					top: 8,
					bottom: 24,
				})
				.show(ui, |ui| {
					ui.spacing_mut().item_spacing.y = 12.0;
					let is_narrow = ui.ctx().content_rect().width() < 960.0;

					for name in names {
						self.field(ui, name, Some(if is_narrow { 160.0 } else { 192.0 }));
					}
				});
		}
	}

	/// The two switches of every source stay under the two words of the heading
	fn switches(&mut self, ui: &mut Ui, row: Rect, service: &Service) {
		for (column, name, kind) in [(1.0, service.music, self.text.music), (0.0, service.lyrics, self.text.lyrics)] {
			if name.is_empty() {
				continue;
			}

			let place = Rect::from_center_size(switch_place(row, column).center(), vec2(36.0, 20.0));
			let label = format!("{}: {kind}", service.title);

			widgets::over(ui, place, Layout::default(), |ui| self.switch(ui, name, &label));
		}
	}

	fn names(&self, service: &Service) -> Vec<&'a str> {
		let config = self.config;

		let mut names: Vec<&str> = config
			.settings
			.keys()
			.chain(config.secrets.keys())
			.map(String::as_str)
			.filter(|name| name.split('.').next() == Some(service.id))
			.collect();

		names.sort_by_key(|name| fields::position(name));
		names
	}

	fn field(&mut self, ui: &mut Ui, name: &str, beside: Option<f32>) {
		let label = fields::label(name, self.text);

		let control = |board: &mut Self, ui: &mut Ui, label: Response| {
			ui.spacing_mut().item_spacing.y = 6.0;
			let lines = board.shown(name).lines().count().max(2);
			let list_height = 16.0 + (0..lines).map(|_| 20.0).sum::<f32>();
			let shown = fields::label(name, board.text);
			board.control(ui, name, shown, f32::INFINITY, list_height).labelled_by(label.id);
			board.notes(ui, name);
		};

		match beside {
			None => {
				ui.vertical(|ui| {
					ui.spacing_mut().item_spacing.y = 6.0;
					let label = ui.label(theme::small(label, theme::SECOND));
					control(self, ui, label);
				});
			}
			Some(width) => {
				ui.horizontal_top(|ui| {
					let label = ui
						.vertical(|ui| {
							ui.set_width(width);
							ui.add_space(6.0);
							widgets::paragraph(ui, theme::small(label, theme::SECOND))
						})
						.inner;

					ui.add_space(12.0);
					ui.vertical(|ui| {
						ui.set_width(ui.available_width().min(416.0));
						control(self, ui, label);
					});
				});
			}
		}
	}

	fn notes(&self, ui: &mut Ui, name: &str) {
		if self.config.is_file_only(name) {
			widgets::paragraph(ui, theme::small(self.text.file_only, theme::MUTED));
		} else if let Some(hint) = fields::hint(name, self.text) {
			widgets::paragraph(ui, theme::small(hint, theme::MUTED));
		}

		let is_new_address = matches!(self.edits.get(name), Some(Edit::Typed(address)) if !address.trim().is_empty());
		if !is_new_address {
			return;
		}

		let forgotten: Vec<&str> = fields::sent_to(name)
			.iter()
			.filter(|secret| self.config.secrets.get(**secret) == Some(&true) && !self.edits.contains_key(**secret))
			.map(|secret| fields::label(secret, self.text))
			.collect();

		if !forgotten.is_empty() {
			widgets::paragraph(ui, theme::small((self.text.forgotten)(&forgotten.join(", ")), theme::WARNING));
		}
	}

	fn shown(&self, name: &str) -> String {
		match self.edits.get(name) {
			Some(Edit::Typed(typed)) => typed.clone(),
			Some(_) => String::new(),
			None => self.config.shown(name),
		}
	}

	fn mark(&self, name: &str) -> Mark {
		match self.edits.get(name) {
			None => Mark::None,
			Some(edit) if self.config.value(name, edit).is_some() => Mark::Edited,
			Some(_) => Mark::Invalid,
		}
	}

	fn control(&mut self, ui: &mut Ui, name: &str, label: &str, width: f32, list_height: f32) -> Response {
		let kind = self.config.kind(name);
		let enabled = !self.config.is_file_only(name);
		let mark = self.mark(name);

		let is_set = match kind {
			Kind::Flag => {
				return ui
					.vertical(|ui| {
						ui.add_space(6.0);
						self.switch(ui, name, label)
					})
					.inner;
			}
			Kind::Secret { is_set } => is_set,
			_ => false,
		};

		let is_secret = matches!(kind, Kind::Secret { .. });
		let is_cleared = matches!(self.edits.get(name), Some(Edit::Clear));

		let hint = match (is_secret, is_cleared, is_set) {
			(false, ..) => "",
			(true, true, _) => self.text.will_be_cleared,
			(true, false, true) => self.text.is_set,
			(true, false, false) => self.text.not_set,
		};

		let mut typed = if is_secret && !self.edits.contains_key(name) {
			String::new()
		} else {
			self.shown(name)
		};
		let mut input = Input {
			id: Id::unique(("setting", name)),
			hint,
			mark,
			enabled,
			password: is_secret,
			width,
			list_height: (kind == Kind::List).then_some(list_height),
		};

		if matches!(kind, Kind::Whole | Kind::Decimal) {
			input.width = 112.0;
		}

		if !is_secret {
			let response = input.show(ui, &mut typed);
			if response.changed() {
				if typed == self.config.shown(name) {
					self.edits.remove(name);
				} else {
					self.edits.insert(name.to_owned(), Edit::Typed(typed));
				}
			}
			return response;
		}

		ui.horizontal(|ui| {
			let button = if is_cleared { self.text.keep } else { self.text.clear };
			let has_button = is_set && enabled;

			if has_button {
				input.width = ui.available_width() - widgets::button_width(ui, button) - 8.0;
			}

			let response = input.show(ui, &mut typed);
			if response.changed() {
				if typed.is_empty() {
					self.edits.remove(name);
				} else {
					self.edits.insert(name.to_owned(), Edit::Typed(typed));
				}
			}

			if has_button && widgets::button(ui, button, Tone::Plain).clicked() {
				if is_cleared {
					self.edits.remove(name);
				} else {
					self.edits.insert(name.to_owned(), Edit::Clear);
				}
			}

			response
		})
		.inner
	}

	fn switch(&mut self, ui: &mut Ui, name: &str, label: &str) -> Response {
		let enabled = !self.config.is_file_only(name);
		let current = self.config.is_on(name);
		let mut on = match self.edits.get(name) {
			Some(Edit::Flag(on)) => *on,
			_ => current,
		};

		let response = widgets::switch(ui, &mut on, enabled, self.mark(name), label);

		if response.changed() {
			if on == current {
				self.edits.remove(name);
			} else {
				self.edits.insert(name.to_owned(), Edit::Flag(on));
			}
		}

		if enabled { response } else { response.on_hover_text(self.text.was_off) }
	}
}

pub fn card_of_width(ui: &mut Ui, width: f32, content: impl FnOnce(&mut Ui)) -> Rect {
	ui.vertical(|ui| {
		ui.set_width(width);
		widgets::card()
			.show(ui, |ui| {
				ui.set_width(ui.available_width());
				ui.spacing_mut().item_spacing = vec2(8.0, 16.0);
				content(ui);
			})
			.response
			.rect
	})
	.inner
}

fn flip(open: &mut BTreeSet<&'static str>, id: &'static str) {
	if !open.remove(id) {
		open.insert(id);
	}
}

/// The place of a switch in a row, counted from the right
fn switch_place(row: Rect, column: f32) -> Rect {
	let right = row.right() - INSET - column * SWITCH_COLUMN;
	Rect::from_x_y_ranges(right - SWITCH_COLUMN..=right, row.y_range())
}

/// A line of the sources, with an arrow when it opens
fn row(ui: &mut Ui, title: &str, color: Color32, is_open: Option<bool>) -> (Rect, Response) {
	let sense = if is_open.is_some() { Sense::click() } else { Sense::hover() };
	let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_HEIGHT), sense);

	ui.painter().hline(rect.x_range(), rect.top(), theme::HAIRLINE);

	let galley = WidgetText::from(theme::medium(title, theme::BODY).color(color)).into_galley(ui, None, f32::INFINITY, TextStyle::Body);
	let place = pos2(rect.left() + INSET, rect.center().y - galley.size().y / 2.0);
	let end = place.x + galley.size().x;

	let Some(is_open) = is_open else {
		response.widget_info(|| WidgetInfo::labeled(Role::Label, true, title));
		ui.painter().galley(place, galley, color);
		return (rect, response);
	};

	response.widget_info(|| WidgetInfo::selected(Role::DisclosureTriangle, true, is_open, title));

	if response.hovered() {
		ui.painter().rect_filled(rect, 0.0, theme::HOVER);
	}

	ui.painter().galley(place, galley, color);

	let tip = if is_open { -2.0 } else { 2.0 };
	let arrow = pos2(end + 16.0, rect.center().y);
	ui.painter().line(
		vec![arrow + vec2(-4.0, -tip), arrow + vec2(0.0, tip), arrow + vec2(4.0, -tip)],
		Stroke::new(1.5, theme::MUTED),
	);

	(rect, response.on_hover_cursor(CursorIcon::PointingHand))
}
