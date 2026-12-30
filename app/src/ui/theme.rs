//! The palette of `SonaMeta`. Violet is the main line of a chart and marks what is not applied yet, green what is on, amber a warning, rose a failure.

use std::{collections::BTreeMap, sync::Arc};

use eframe::egui::{
	Color32, Context, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, FontTweak, Margin, RichText, Shadow, Stroke, TextStyle, TextWrapMode, Theme,
	Vec2, Visuals, epaint::text::VariationCoords, style::ScrollStyle, vec2,
};

pub const SIDE: Color32 = Color32::from_rgb(14, 13, 17);
pub const BACKGROUND: Color32 = Color32::from_rgb(19, 18, 23);
pub const CARD: Color32 = Color32::from_rgb(27, 26, 32);
pub const RAISED: Color32 = Color32::from_rgb(39, 37, 46);
pub const RAISED_HIGH: Color32 = Color32::from_rgb(51, 48, 60);
/// The color of the text at 8% and at 3%
pub const LINE: Color32 = Color32::from_rgba_premultiplied(19, 19, 19, 20);
pub const HOVER: Color32 = Color32::from_rgba_premultiplied(7, 7, 7, 8);

pub const TEXT: Color32 = Color32::from_rgb(237, 237, 240);
pub const SECOND: Color32 = Color32::from_rgb(165, 165, 174);
pub const MUTED: Color32 = Color32::from_rgb(138, 138, 148);

pub const VIOLET: Color32 = Color32::from_rgb(139, 92, 246);
/// Violet at 22%
pub const VIOLET_TINT: Color32 = Color32::from_rgba_premultiplied(31, 20, 54, 56);
pub const LILAC: Color32 = Color32::from_rgb(201, 167, 255);
pub const GOOD: Color32 = Color32::from_rgb(76, 195, 138);
pub const WARNING: Color32 = Color32::from_rgb(229, 169, 60);
pub const BAD: Color32 = Color32::from_rgb(240, 96, 122);

pub const TINY: f32 = 12.0;
pub const SMALL: f32 = 13.0;
pub const BODY: f32 = 14.0;
pub const LINE_HEIGHT: f32 = 20.0;

pub const RADIUS: CornerRadius = CornerRadius::same(14);
pub const RADIUS_CONTROL: CornerRadius = CornerRadius::same(8);
pub const HAIRLINE: Stroke = Stroke { width: 1.0, color: LINE };
pub const CONTROL_HEIGHT: f32 = 32.0;

pub const ICON: &[u8] = include_bytes!("../../assets/icon.png");

/// Text in one of the weights and widths of the font
pub fn styled(text: impl Into<String>, size: f32, weight: f32, width: f32) -> RichText {
	RichText::new(text).size(size).variation(b"wght", weight).variation(b"wdth", width)
}

pub fn medium(text: impl Into<String>, size: f32) -> RichText {
	styled(text, size, 500.0, 100.0)
}

pub fn heading(text: impl Into<String>) -> RichText {
	styled(text, 15.0, 600.0, 108.0).color(TEXT)
}

pub fn small(text: impl Into<String>, color: Color32) -> RichText {
	body(text, color).size(SMALL)
}

pub fn body(text: impl Into<String>, color: Color32) -> RichText {
	RichText::new(text).line_height(Some(LINE_HEIGHT)).color(color)
}

pub fn install(context: &Context) {
	context.set_theme(Theme::Dark);

	let archivo = "Archivo".to_owned();

	// The file opens on its semi-bold
	let font = FontData::from_static(include_bytes!("../../assets/Archivo.ttf")).tweak(FontTweak {
		coords: VariationCoords::new([(b"wght", 400.0)]),
		..FontTweak::default()
	});

	context.set_fonts(FontDefinitions {
		font_data: BTreeMap::from([(archivo.clone(), Arc::new(font))]),
		families: BTreeMap::from([(FontFamily::Proportional, vec![archivo.clone()]), (FontFamily::Monospace, vec![archivo])]),
	});

	context.style_mut_of(Theme::Dark, |style| {
		let font = |size| FontId::new(size, FontFamily::Proportional);

		style.text_styles = BTreeMap::from([
			(TextStyle::Small, font(SMALL)),
			(TextStyle::Body, font(BODY)),
			(TextStyle::Button, font(SMALL)),
			(TextStyle::Heading, font(15.0)),
			(TextStyle::Monospace, font(SMALL)),
		]);

		style.wrap_mode = Some(TextWrapMode::Extend);
		style.animation_time = 0.12;
		style.interaction.selectable_labels = false;

		style.spacing.item_spacing = Vec2::splat(8.0);
		style.spacing.button_padding = vec2(12.0, 4.0);
		style.spacing.interact_size.y = CONTROL_HEIGHT;
		style.spacing.menu_margin = Margin::same(4);
		style.spacing.scroll = ScrollStyle {
			bar_width: 8.0,
			..ScrollStyle::solid()
		};

		let shadow = Shadow {
			offset: [0, 8],
			blur: 32,
			spread: 0,
			color: Color32::from_black_alpha(115),
		};

		let visuals = &mut style.visuals;
		*visuals = Visuals::dark();
		visuals.panel_fill = BACKGROUND;
		visuals.window_fill = RAISED;
		visuals.window_stroke = HAIRLINE;
		visuals.window_corner_radius = RADIUS;
		visuals.menu_corner_radius = RADIUS_CONTROL;
		visuals.window_shadow = shadow;
		visuals.popup_shadow = shadow;
		visuals.extreme_bg_color = BACKGROUND;
		visuals.selection.bg_fill = VIOLET.gamma_multiply(0.45);
		visuals.selection.stroke = Stroke::new(1.0, TEXT);

		let widgets = &mut visuals.widgets;
		for (widget, fill, color) in [
			(&mut widgets.noninteractive, CARD, TEXT),
			(&mut widgets.inactive, RAISED, TEXT),
			(&mut widgets.hovered, RAISED_HIGH, TEXT),
			(&mut widgets.active, RAISED_HIGH, TEXT),
			(&mut widgets.open, RAISED_HIGH, TEXT),
		] {
			widget.bg_fill = fill;
			widget.weak_bg_fill = fill;
			widget.bg_stroke = HAIRLINE;
			widget.fg_stroke = Stroke::new(1.0, color);
			widget.corner_radius = RADIUS_CONTROL;
			widget.expansion = 0.0;
		}

		// The handle of the scroll bar
		widgets.inactive.bg_fill = Color32::from_rgb(58, 58, 64);
		widgets.hovered.bg_fill = Color32::from_rgb(74, 74, 82);
		widgets.active.bg_fill = Color32::from_rgb(74, 74, 82);
	});
}
