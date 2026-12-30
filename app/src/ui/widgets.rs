//! The controls of the page.

use std::sync::Arc;

use eframe::egui::{
	Align, Align2, Button, Color32, Context, CursorIcon, FontId, Frame, Galley, Id, Label, Layout, Margin, Rect, Response, RichText, Role, Sense, Stroke,
	StrokeKind, TextBuffer, TextEdit, TextStyle, TextWrapMode, Ui, UiBuilder, WidgetInfo, WidgetText, emath::NumExt, lerp, pos2, vec2,
};

use super::theme;

#[derive(Clone, Copy, PartialEq)]
pub enum Tone {
	Plain,
	Primary,
	Danger,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Mark {
	None,
	Edited,
	Invalid,
}

pub fn button(ui: &mut Ui, label: &str, tone: Tone) -> Response {
	let width = button_width(ui, label).at_most(ui.available_width());

	ui.scope(|ui| {
		let widgets = &mut ui.visuals_mut().widgets;

		if tone == Tone::Primary {
			widgets.inactive.weak_bg_fill = theme::TEXT;
			widgets.hovered.weak_bg_fill = Color32::WHITE;
			widgets.active.weak_bg_fill = Color32::WHITE;
		}

		let color = match tone {
			Tone::Plain => theme::TEXT,
			Tone::Primary => theme::BACKGROUND,
			Tone::Danger => theme::BAD,
		};

		let text = theme::medium(label, theme::SMALL).color(color);
		ui.add(Button::new(text).min_size(vec2(width, theme::CONTROL_HEIGHT)))
			.on_hover_cursor(CursorIcon::PointingHand)
	})
	.inner
}

/// The width a button takes for this label
pub fn button_width(ui: &Ui, label: &str) -> f32 {
	let padding = ui.spacing().button_padding.x + ui.visuals().widgets.inactive.bg_stroke.width;
	text_width(ui, theme::medium(label, theme::SMALL)) + 2.0 * padding
}

pub fn text_width(ui: &Ui, text: RichText) -> f32 {
	galley(ui, text, f32::INFINITY).size().x.ceil()
}

pub fn text_height(ui: &Ui, text: RichText, width: f32) -> f32 {
	galley(ui, text, width).size().y
}

fn galley(ui: &Ui, text: RichText, width: f32) -> Arc<Galley> {
	WidgetText::from(text).into_galley(ui, Some(TextWrapMode::Wrap), width, TextStyle::Body)
}

pub fn switch(ui: &mut Ui, on: &mut bool, enabled: bool, mark: Mark, label: &str) -> Response {
	let sense = if enabled { Sense::click() } else { Sense::hover() };
	let (rect, mut response) = ui.allocate_exact_size(vec2(36.0, 20.0), sense);

	if response.clicked() {
		*on = !*on;
		response.mark_changed();
	}

	response.widget_info(|| WidgetInfo::selected(Role::Switch, enabled, *on, label));

	let turned = ui.ctx().animate_bool_responsive(response.id, *on);
	let opacity = if enabled { 1.0 } else { 0.4 };
	let track = theme::RAISED_HIGH.lerp_to_gamma(theme::GOOD, turned).gamma_multiply(opacity);
	let knob = theme::SECOND.lerp_to_gamma(theme::SIDE, turned).gamma_multiply(opacity);
	let center = pos2(lerp(rect.left() + 10.0..=rect.right() - 10.0, turned), rect.center().y);

	ui.painter().rect_filled(rect, 10.0, track);
	ui.painter().circle_filled(center, 7.0, knob);

	if mark == Mark::Edited {
		ui.painter()
			.rect_stroke(rect.expand(2.0), 12.0, Stroke::new(2.0, theme::VIOLET), StrokeKind::Outside);
	}

	if enabled {
		response.on_hover_cursor(CursorIcon::PointingHand)
	} else {
		response
	}
}

pub struct Input<'a> {
	pub id: Id,
	pub hint: &'a str,
	pub mark: Mark,
	pub enabled: bool,
	pub password: bool,
	pub width: f32,
	/// The height of a list, nothing for a single line
	pub list_height: Option<f32>,
}

impl Input<'_> {
	pub fn show(self, ui: &mut Ui, text: &mut String) -> Response {
		let hovered = self.enabled && ui.ctx().read_response(self.id).is_some_and(|response| response.hovered());

		let line = match self.mark {
			Mark::Edited => theme::VIOLET,
			Mark::Invalid => theme::BAD,
			Mark::None if hovered => theme::MUTED,
			Mark::None => theme::LINE,
		};

		// A list only: the layout of egui is the one that hides a password
		let mut spaced = |ui: &Ui, text: &dyn TextBuffer, width: f32| galley(ui, theme::small(text.as_str(), theme::TEXT), width);

		let (edit, margin) = match self.list_height {
			Some(height) => {
				let edit = TextEdit::multiline(text)
					.layouter(&mut spaced)
					.min_size(vec2(0.0, height))
					.font(FontId::proportional(theme::SMALL));

				(
					edit,
					Margin {
						left: 33,
						..Margin::symmetric(9, 5)
					},
				)
			}
			None => (TextEdit::singleline(text).min_size(vec2(0.0, theme::CONTROL_HEIGHT)), Margin::symmetric(9, 7)),
		};

		let edit = edit
			.id(self.id)
			.password(self.password)
			.hint_text(RichText::new(self.hint).color(theme::MUTED))
			.desired_width(self.width)
			.frame(
				Frame::new()
					.fill(theme::BACKGROUND)
					.stroke(Stroke::new(1.0, line))
					.corner_radius(theme::RADIUS_CONTROL)
					.inner_margin(margin),
			);

		if self.list_height.is_none() {
			return ui.add_enabled(self.enabled, edit);
		}

		let output = ui.add_enabled_ui(self.enabled, |ui| edit.show(ui)).inner;

		// The lines are numbered: in most lists, the first one goes first. A long line that wraps counts once
		let mut number = 0;
		let mut is_new = true;

		for row in &output.galley.rows {
			if is_new {
				number += 1;
				let place = output.galley_pos + vec2(-12.0, row.pos.y + theme::LINE_HEIGHT / 2.0);
				ui.painter()
					.text(place, Align2::RIGHT_CENTER, number, FontId::proportional(theme::TINY), theme::MUTED);
			}
			is_new = row.ends_with_newline;
		}

		output.response.response
	}
}

pub fn card() -> Frame {
	Frame::new()
		.fill(theme::CARD)
		.stroke(theme::HAIRLINE)
		.corner_radius(theme::RADIUS)
		.inner_margin(Margin {
			left: 24,
			right: 24,
			top: 20,
			bottom: 24,
		})
}

/// Shows this over what is already there, without moving what follows
pub fn over<R>(ui: &mut Ui, place: Rect, layout: Layout, content: impl FnOnce(&mut Ui) -> R) -> R {
	content(&mut ui.new_child(UiBuilder::new().max_rect(place).layout(layout)))
}

/// Text that goes to the next line
pub fn paragraph(ui: &mut Ui, text: RichText) -> Response {
	ui.add(Label::new(text).wrap())
}

pub fn lamp(ui: &mut Ui, color: Color32) {
	let (rect, _) = ui.allocate_exact_size(vec2(8.0, 20.0), Sense::hover());
	ui.painter().circle_filled(rect.center(), 4.0, color);
}

/// The violet count of what is not applied yet, with its right side at this place
pub fn count_ending_at(ui: &Ui, right: f32, middle: f32, text: String) {
	let galley = galley(ui, theme::medium(text, theme::TINY).color(theme::LILAC), f32::INFINITY);
	let rect = Rect::from_min_size(pos2(right - galley.size().x - 12.0, middle - 10.0), vec2(galley.size().x + 12.0, 20.0));

	ui.painter().rect_filled(rect, 4.0, theme::VIOLET_TINT);
	ui.painter()
		.galley(Align2::CENTER_CENTER.anchor_size(rect.center(), galley.size()).min, galley, theme::LILAC);
}

/// A row of buttons that starts from the right, in reading order
pub fn from_the_right<R>(ui: &mut Ui, height: f32, buttons: impl FnOnce(&mut Ui) -> R) -> R {
	ui.allocate_ui_with_layout(vec2(ui.available_width(), height), Layout::right_to_left(Align::Center), buttons)
		.inner
}

/// Shows where the keyboard is
pub fn focus_ring(context: &Context) {
	let Some(response) = context.memory(eframe::egui::Memory::focused).and_then(|id| context.read_response(id)) else {
		return;
	};

	context
		.layer_painter(response.layer_id)
		.with_clip_rect(response.interact_rect.expand(4.0))
		.rect_stroke(response.rect.expand(2.0), 10.0, Stroke::new(2.0, theme::LILAC), StrokeKind::Outside);
}
