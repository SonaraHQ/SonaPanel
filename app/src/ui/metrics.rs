//! The metrics of a node, as charts.

use std::{
	mem,
	time::{Duration, Instant},
};

use eframe::egui::{Align, Color32, Layout, Mesh, Pos2, Rect, Role, Sense, Shape, Stroke, TextStyle, Ui, WidgetInfo, WidgetText, pos2, vec2};

use super::{board::card_of_width, theme, widgets};
use crate::{
	node::stats::{Monitor, Stats},
	text::Text,
};

/// The end dot, and half of the highest label
const PLOT_MARGIN: f32 = 8.0;

/// Two answers further apart than this are not joined: the node was silent in between
const SILENCE: Duration = Duration::from_secs(75);

/// The charts are not empty at the start: they begin with 5 minutes and grow up to an hour
const SHORTEST: Duration = Duration::from_mins(5);
const LONGEST: Duration = Duration::from_hours(1);

const MEGABYTE: f32 = 1_048_576.0;
const GIGABYTE: f32 = 1_073_741_824.0;

struct Line {
	label: &'static str,
	color: Color32,
	value: fn(&Stats) -> f32,
	/// A limit is drawn dashed: it is not something that was measured
	is_limit: bool,
}

struct Chart<'a> {
	title: &'a str,
	/// On the other side of the title
	note: Option<String>,
	/// The size of its numbers, and the height of its lines
	size: (f32, f32),
	/// The first one is what the chart is about, the second one gives it a scale
	lines: [Line; 2],
	top: fn(f32) -> f32,
	shown: fn(&Text, f32) -> String,
}

pub fn show(ui: &mut Ui, monitor: &Monitor, text: &'static Text) {
	if let Some(failure) = &monitor.failure {
		ui.horizontal_top(|ui| {
			widgets::lamp(ui, theme::BAD);
			widgets::paragraph(ui, theme::body(failure.explain(text), theme::TEXT));
		});
	}

	if monitor.samples.is_empty() {
		if monitor.failure.is_none() {
			ui.label(theme::body(text.reading_metrics, theme::SECOND));
		}
		return;
	}

	let players = Chart {
		title: text.players,
		note: monitor.now().map(|stats| (text.up_since)(&uptime(text, stats.uptime))),
		size: (44.0, 184.0),
		lines: [
			Line {
				label: text.playing,
				color: theme::VIOLET,
				value: |stats| stats.playing_players,
				is_limit: false,
			},
			Line {
				label: text.connected,
				color: theme::SECOND,
				value: |stats| stats.players,
				is_limit: false,
			},
		],
		top: |highest| round_top(highest.max(4.0)),
		shown: number,
	};

	let processor = Chart {
		title: text.processor,
		note: monitor.now().map(|stats| (text.cores)(&number(text, stats.cpu.cores))),
		size: (24.0, 124.0),
		lines: [
			Line {
				label: text.this_node,
				color: theme::VIOLET,
				value: |stats| stats.cpu.lavalink_load,
				is_limit: false,
			},
			Line {
				label: text.whole_machine,
				color: theme::SECOND,
				value: |stats| stats.cpu.system_load,
				is_limit: false,
			},
		],
		top: |highest| round_top(highest.max(0.1) * 100.0) / 100.0,
		shown: percent,
	};

	let memory = Chart {
		title: text.memory,
		note: None,
		size: (24.0, 124.0),
		lines: [
			Line {
				label: text.used,
				color: theme::VIOLET,
				value: |stats| stats.memory.used,
				is_limit: false,
			},
			Line {
				label: text.maximum,
				color: theme::SECOND,
				value: |stats| stats.memory.reservable,
				is_limit: true,
			},
		],
		top: |highest| highest,
		shown: size,
	};

	let available = ui.available_width();
	let is_wide = available >= 784.0;
	let width = if is_wide { (available - 16.0) / 2.0 } else { available };
	let layout = if is_wide {
		Layout::left_to_right(Align::Min)
	} else {
		Layout::top_down(Align::Min)
	};

	card_of_width(ui, available, |ui| players.show(ui, monitor, text));

	ui.with_layout(layout, |ui| {
		ui.spacing_mut().item_spacing.x = 16.0;
		card_of_width(ui, width, |ui| processor.show(ui, monitor, text));
		card_of_width(ui, width, |ui| memory.show(ui, monitor, text));
	});
}

impl Chart<'_> {
	fn show(&self, ui: &mut Ui, monitor: &Monitor, text: &Text) {
		ui.spacing_mut().interact_size.y = theme::LINE_HEIGHT;

		ui.horizontal(|ui| {
			ui.label(theme::heading(self.title));

			if let Some(note) = &self.note {
				widgets::from_the_right(ui, theme::LINE_HEIGHT, |ui| ui.label(theme::small(note, theme::MUTED)));
			}
		});

		ui.horizontal(|ui| {
			ui.spacing_mut().item_spacing.x = 32.0;

			for line in &self.lines {
				let value = monitor.now().map_or_else(|| "-".to_owned(), |stats| (self.shown)(text, (line.value)(stats)));

				ui.vertical(|ui| {
					ui.spacing_mut().item_spacing = vec2(8.0, 0.0);
					ui.label(theme::styled(value, self.size.0, 600.0, 112.0));
					key(ui, line.color, theme::small(line.label, theme::SECOND));
				});
			}
		});

		self.plot(ui, monitor, text);
	}

	fn plot(&self, ui: &mut Ui, monitor: &Monitor, text: &Text) {
		let (Some((first, _)), Some((last, _))) = (monitor.samples.front(), monitor.samples.back()) else {
			return;
		};

		let now = Instant::now();
		let end = if monitor.failure.is_some() { now } else { *last };
		let span = end.duration_since(*first).clamp(SHORTEST, LONGEST);

		let highest = monitor
			.samples
			.iter()
			.flat_map(|(_, stats)| self.lines.iter().map(|line| (line.value)(stats)))
			.fold(0.0, f32::max);
		let top = (self.top)(highest);

		let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), self.size.1 + 24.0), Sense::hover());
		response.widget_info(|| WidgetInfo::labeled(Role::Image, true, self.title));

		let label =
			|words: String| WidgetText::from(theme::small(words, theme::MUTED).size(theme::TINY)).into_galley(ui, None, f32::INFINITY, TextStyle::Small);

		let levels = [top, top / 2.0, 0.0].map(|level| (level, label((self.shown)(text, level))));
		let gutter = levels.iter().map(|(_, galley)| galley.size().x).fold(0.0, f32::max) + 12.0;

		let plot = Rect::from_min_max(
			pos2(rect.left() + gutter, rect.top() + PLOT_MARGIN),
			pos2(rect.right() - PLOT_MARGIN, rect.top() + self.size.1 - PLOT_MARGIN),
		);

		let height = |value: f32| plot.bottom() - plot.height() * value / top;
		let place = |at: Instant| plot.right() - plot.width() * end.duration_since(at).div_duration_f32(span);

		let painter = ui.painter();

		for (level, galley) in levels {
			let y = height(level);
			painter.hline(plot.left()..=rect.right(), y, theme::HAIRLINE);
			painter.galley(pos2(plot.left() - 12.0 - galley.size().x, y - galley.size().y / 2.0), galley, theme::MUTED);
		}

		let oldest = label((text.minutes_ago)(span.as_secs() / 60));
		painter.galley(pos2(plot.left(), rect.bottom() - oldest.size().y), oldest, theme::MUTED);

		let middle = label((text.minutes_ago)(span.as_secs() / 120));
		painter.galley(
			pos2(plot.center().x - middle.size().x / 2.0, rect.bottom() - middle.size().y),
			middle,
			theme::MUTED,
		);

		let newest = label(text.now.to_owned());
		painter.galley(rect.right_bottom() - newest.size(), newest, theme::MUTED);

		let shown = || monitor.samples.iter().filter(|(at, _)| end.duration_since(*at) <= span);
		let dot = |center: Pos2, color: Color32| painter.circle(center, 5.0, color, Stroke::new(2.0, theme::CARD));

		// The main line is drawn last, over the other one, and lights what is under it
		for (line, is_main) in self.lines.iter().zip([true, false]).rev() {
			let draw = |points: Vec<Pos2>| {
				if line.is_limit {
					painter.extend(Shape::dashed_line(&points, Stroke::new(1.5, line.color), 6.0, 4.0));
					return;
				}

				if is_main {
					painter.add(light(&points, plot.bottom(), line.color));
				}

				painter.line(points, Stroke::new(2.0, line.color));
			};

			let mut points = Vec::with_capacity(monitor.samples.len());
			let mut before = *first;

			for (at, stats) in shown() {
				if at.duration_since(before) > SILENCE {
					draw(mem::take(&mut points));
				}

				points.push(pos2(place(*at), height((line.value)(stats))));
				before = *at;
			}

			let tip = points.last().copied();
			draw(points);

			if let Some(tip) = tip
				&& !line.is_limit
			{
				dot(tip, line.color);
			}
		}

		let Some(mouse) = response.hover_pos() else { return };

		let distance = |at: Instant| (place(at) - mouse.x).abs();
		let Some((at, stats)) = shown().min_by(|(one, _), (other, _)| distance(*one).total_cmp(&distance(*other))) else {
			return;
		};

		painter.vline(place(*at), plot.y_range(), Stroke::new(1.0, theme::MUTED));
		for line in self.lines.iter().rev() {
			dot(pos2(place(*at), height((line.value)(stats))), line.color);
		}

		response.on_hover_ui_at_pointer(|ui| {
			ui.spacing_mut().item_spacing.y = 2.0;
			ui.spacing_mut().interact_size.y = theme::LINE_HEIGHT;

			let minutes = now.duration_since(*at).as_secs() / 60;
			let when = if minutes == 0 { text.now.to_owned() } else { (text.minutes_ago)(minutes) };
			ui.label(theme::small(when, theme::SECOND));

			for line in &self.lines {
				let words = format!("{}  {}", line.label, (self.shown)(text, (line.value)(stats)));
				key(ui, line.color, theme::small(words, theme::TEXT));
			}
		});
	}
}

/// From the line down to the bottom of the chart, fading out
fn light(points: &[Pos2], bottom: f32, color: Color32) -> Mesh {
	let mut mesh = Mesh::default();

	for (point, left) in points.iter().zip((0..).step_by(2)) {
		mesh.colored_vertex(*point, color.gamma_multiply(0.3));
		mesh.colored_vertex(pos2(point.x, bottom), Color32::TRANSPARENT);

		if left > 0 {
			mesh.add_triangle(left - 2, left - 1, left);
			mesh.add_triangle(left - 1, left, left + 1);
		}
	}

	mesh
}

/// A word next to the color of its line
fn key(ui: &mut Ui, color: Color32, words: eframe::egui::RichText) {
	ui.horizontal(|ui| {
		let (rect, _) = ui.allocate_exact_size(vec2(12.0, theme::LINE_HEIGHT), Sense::hover());
		ui.painter().hline(rect.x_range(), rect.center().y, Stroke::new(2.0, color));
		ui.label(words);
	});
}

/// The top of a chart, chosen so that its middle is a round number too
fn round_top(highest: f32) -> f32 {
	let half = highest / 2.0;
	let unit = 10.0_f32.powf(half.log10().floor());

	[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 8.0, 10.0]
		.into_iter()
		.map(|step| step * unit)
		.find(|round| *round >= half)
		.unwrap_or(half)
		* 2.0
}

/// One decimal under 10, when it says something
pub fn number(text: &Text, value: f32) -> String {
	let precise = format!("{value:.1}");

	if value < 10.0 && !precise.ends_with(".0") {
		precise.replace('.', text.decimal_point)
	} else {
		format!("{value:.0}")
	}
}

pub fn percent(text: &Text, load: f32) -> String {
	number(text, load * 100.0) + text.percent
}

fn size(text: &Text, bytes: f32) -> String {
	if bytes >= GIGABYTE {
		number(text, bytes / GIGABYTE) + text.gigabytes
	} else {
		format!("{:.0}{}", bytes / MEGABYTE, text.megabytes)
	}
}

fn uptime(text: &Text, milliseconds: u64) -> String {
	let minutes = milliseconds / 60_000;
	let hours = minutes / 60;
	let days = hours / 24;

	match (days, hours) {
		(0, 0) => format!("{minutes} min"),
		(0, _) => format!("{hours} h {} min", minutes % 60),
		_ => format!("{days} {} {} h", text.day, hours % 24),
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::text::known;

	#[test]
	fn the_top_and_its_middle_are_round() {
		assert_eq!([4.0, 42.0, 85.0, 100.0, 101.0].map(round_top), [4.0, 60.0, 100.0, 100.0, 120.0]);
	}

	#[test]
	fn the_numbers_follow_the_language() {
		let Some(text) = known("fr") else { return };

		assert_eq!(percent(text, 0.004), "0,4\u{a0}%");
		assert_eq!(percent(text, 0.12), "12\u{a0}%");
		assert_eq!(size(text, 1.2 * GIGABYTE), "1,2\u{a0}Go");
		assert_eq!(size(text, 512.0 * MEGABYTE), "512\u{a0}Mo");
		assert_eq!(uptime(text, 273_600_000), "3 j 4 h");
	}
}
