/* The metrics of a node, as charts. The script only adds the numbers under the pointer */

use std::{fmt::Write, iter};

use leptos::prelude::*;
use serde_json::json;

use crate::{
	node::stats::{Monitor, Sample, Stats, View},
	text::Text,
};

pub const HOURS: [u32; 3] = [1, 6, 24];

const MEGABYTE: f32 = 1_048_576.0;
const GIGABYTE: f32 = 1_073_741_824.0;

struct Line {
	label: &'static str,
	now: Option<f32>,
	value: fn(&Sample) -> f32,
}

struct Chart<'a> {
	id: &'static str,
	title: &'static str,
	note: Option<String>,
	/* What the chart is about, then what gives it a scale */
	lines: [Line; 2],
	/* A limit is drawn dashed: it is not something that was measured */
	has_limit: bool,
	top: fn(f32) -> f32,
	shown: fn(&Text, f32) -> String,
	view: &'a View,
	text: &'static Text,
}

pub fn charts(monitor: &Monitor, hours: u32, address: &str, text: &'static Text) -> impl IntoView + use<> {
	let stats: Option<&Stats> = monitor.now.as_ref().and_then(|now| now.as_ref().ok());

	let failure = match &monitor.now {
		Some(Err(failure)) => Some(view! { <p class="notice bad" role="status">{failure.explain(text).to_owned()}</p> }.into_any()),
		Some(Ok(_)) => None,
		None => Some(view! { <p class="hint">{text.reading_metrics}</p> }.into_any()),
	};

	let is_empty = monitor.samples.is_empty();
	let view = &monitor.view(hours);

	let players = Chart {
		id: "players",
		title: text.players,
		note: stats.map(|stats| (text.up_since)(&duration(text, stats.uptime / 60_000))),
		lines: [
			Line {
				label: text.playing,
				now: stats.map(|stats| stats.playing_players),
				value: |sample| sample.playing,
			},
			Line {
				label: text.connected,
				now: stats.map(|stats| stats.players),
				value: |sample| sample.players,
			},
		],
		has_limit: false,
		top: |highest| round_top(highest.max(4.0)),
		shown: number,
		view,
		text,
	};

	let processor = Chart {
		id: "processor",
		title: text.processor,
		note: stats.map(|stats| (text.cores)(&number(text, stats.cpu.cores))),
		lines: [
			Line {
				label: text.this_node,
				now: stats.map(|stats| stats.cpu.lavalink_load),
				value: |sample| sample.node_load,
			},
			Line {
				label: text.whole_machine,
				now: stats.map(|stats| stats.cpu.system_load),
				value: |sample| sample.machine_load,
			},
		],
		has_limit: false,
		top: |highest| round_top(highest.max(0.1) * 100.0) / 100.0,
		shown: percent,
		view,
		text,
	};

	let memory = Chart {
		id: "memory",
		title: text.memory,
		note: None,
		lines: [
			Line {
				label: text.used,
				now: stats.map(|stats| stats.memory.used),
				value: |sample| sample.memory,
			},
			Line {
				label: text.maximum,
				now: stats.map(|stats| stats.memory.reservable),
				value: |sample| sample.memory_limit,
			},
		],
		has_limit: true,
		top: |highest| highest,
		shown: size,
		view,
		text,
	};

	let spans = HOURS.map(|choice| {
		view! { <a href=format!("{address}?hours={choice}") aria-current=(choice == hours).then_some("true")>{format!("{choice} h")}</a> }
	});

	view! {
		<div class="metrics">
			{failure}
			{(!is_empty).then(|| view! {
				<div class="spans">{spans.collect_view()}</div>
				{[players, processor, memory].map(|chart| chart.card()).collect_view()}
			})}
		</div>
	}
}

impl Chart<'_> {
	fn card(&self) -> impl IntoView + use<> {
		let text = self.text;

		let numbers = self.lines.iter().map(|line| {
			let now = line.now.map_or_else(|| "-".to_owned(), |now| (self.shown)(text, now));

			view! { <div><dt>{line.label}</dt><dd>{now}</dd></div> }
		});

		view! {
			<section class=format!("card chart {}", self.id)>
				<div class="heading">
					<h2>{self.title}</h2>
					<span>{self.note.clone()}</span>
				</div>
				<dl>{numbers.collect_view()}</dl>
				{self.plot()}
			</section>
		}
	}

	/* The lines stretch with the page, in a box of 1000 by 100. The dots do not, so they are placed in percents */
	fn plot(&self) -> impl IntoView + use<> {
		let View { points, end, span, silence } = self.view;
		let text = self.text;

		let values = |sample: &Sample| self.lines.iter().map(|line| (line.value)(sample)).fold(0.0, f32::max);
		let top = (self.top)(points.iter().map(values).fold(0.0, f32::max));

		let across = |sample: &Sample| 100.0 - 100.0 * seconds(end - sample.second) / seconds(*span);
		let down = |value: f32| 100.0 - 100.0 * value / top;

		let [main, other] = self.lines.each_ref().map(|line| {
			let mut path = String::new();
			let mut light = String::new();
			let mut before: Option<&Sample> = None;

			for sample in points {
				let x = across(sample) * 10.0;
				let y = down((line.value)(sample));

				match before {
					Some(before) if sample.second - before.second <= *silence => {
						write!(path, "L{x:.1} {y:.1}").ok();
						write!(light, "L{x:.1} {y:.1}").ok();
					}
					_ => {
						if let Some(before) = before {
							write!(light, "V100H{:.1}", across(before) * 10.0).ok();
						}

						write!(path, "M{x:.1} {y:.1}").ok();
						write!(light, "M{x:.1} 100V{y:.1}").ok();
					}
				}

				before = Some(sample);
			}

			light.push_str("V100Z");
			(path, light)
		});

		let tips = points.last().map(|last| {
			let [main, other] = self.lines.each_ref().map(|line| down((line.value)(last)));
			let x = format!("{:.2}%", across(last));

			view! {
				{(!self.has_limit).then(|| view! { <circle class="other" cx=x.clone() cy=format!("{other:.2}%") r="4"/> })}
				<circle class="main" cx=x cy=format!("{main:.2}%") r="4"/>
			}
		});

		/* One line per point: its place, the height of both dots, then the words */
		let moments = points.iter().map(|sample| {
			let [main, other] = self.lines.each_ref().map(|line| (line.value)(sample));

			json!([
				across(sample),
				down(main),
				down(other),
				ago(text, end - sample.second),
				(self.shown)(text, main),
				(self.shown)(text, other),
			])
		});
		let moments = serde_json::Value::from_iter(moments).to_string();

		let levels = [top, top / 2.0, 0.0].map(|level| view! { <span>{(self.shown)(text, level)}</span> });
		let moments_shown = [*span, span / 2, 0].map(|second| view! { <span>{ago(text, second)}</span> });
		let light_id = format!("light-{}", self.id);

		view! {
			<div class="plot">
				<div class="levels" aria-hidden="true">{levels.collect_view()}</div>
				<div class="lines" data-moments=moments>
					<svg aria-hidden="true">
						<defs>
							<linearGradient id=light_id.clone() x1="0" y1="0" x2="0" y2="1">
								<stop class="lit" offset="0"></stop>
								<stop class="dark" offset="1"></stop>
							</linearGradient>
						</defs>
						{["0%", "50%", "100%"].map(|y| view! { <line class="grid" x1="0" x2="100%" y1=y y2=y></line> }).collect_view()}
						<svg viewBox="0 0 1000 100" preserveAspectRatio="none">
							<path d=main.1 fill=format!("url(#{light_id})")></path>
							<path class="other" class:limit=self.has_limit d=other.0></path>
							<path class="main" d=main.0></path>
						</svg>
						{tips}
					</svg>
				</div>
				<div class="moments" aria-hidden="true">{moments_shown.collect_view()}</div>
			</div>
		}
	}
}

/* The last hour of a node in four moments, as the levels of a mixing desk: flat when nothing plays */
pub fn levels(monitor: &Monitor) -> impl IntoView + use<> {
	let is_up = matches!(monitor.now, Some(Ok(_)));

	let state = match monitor.now {
		None => "levels",
		Some(Ok(_)) => "levels good",
		Some(Err(_)) => "levels bad",
	};

	let points = if is_up { monitor.view(1).points } else { Vec::new() };
	let highest = points.iter().map(|sample| sample.playing).fold(1.0, f32::max);

	let bars = iter::zip([3, 2, 1, 0], ["0", "5", "10", "15"]).map(|(back, x)| {
		let playing = points.iter().rev().nth(back * points.len() / 4).map_or(0.0, |sample| sample.playing);
		let height = 3.0 + 13.0 * playing / highest;

		view! { <rect x=x y=format!("{:.1}", 16.0 - height) width="3" height=format!("{height:.1}") rx="1"></rect> }
	});

	view! { <svg class=state viewBox="0 0 18 16" width="18" height="16" aria-hidden="true">{bars.collect_view()}</svg> }
}

/* A day has 86,400 seconds, which f32 holds exactly */
fn seconds(count: u32) -> f32 {
	std::time::Duration::from_secs(count.into()).as_secs_f32()
}

/* The top of a chart, chosen so that its middle is a round number too */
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

/* One decimal under 10, when it says something */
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

fn ago(text: &Text, second: u32) -> String {
	match second / 60 {
		0 => text.now.to_owned(),
		minutes => (text.ago)(&duration(text, minutes.into())),
	}
}

fn duration(text: &Text, minutes: u64) -> String {
	let hours = minutes / 60;

	match (hours / 24, hours, minutes % 60) {
		(0, 0, _) => format!("{minutes} min"),
		(0, _, 0) | (1, 24, 0) => format!("{hours} h"),
		(0, _, rest) => format!("{hours} h {rest} min"),
		(days, ..) => format!("{days} {} {} h", text.day, hours % 24),
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::text::first_known;

	#[test]
	fn the_top_and_its_middle_are_round() {
		assert_eq!([4.0, 42.0, 85.0, 100.0, 101.0].map(round_top), [4.0, 60.0, 100.0, 100.0, 120.0]);
	}

	#[test]
	fn the_numbers_follow_the_language() {
		let text = first_known("fr");

		assert_eq!(percent(text, 0.004), "0,4\u{a0}%");
		assert_eq!(size(text, 1.2 * GIGABYTE), "1,2\u{a0}Go");
		assert_eq!(ago(text, 20), "maintenant");
		assert_eq!(ago(text, 6 * 3600), "il y a 6 h");
		assert_eq!(duration(text, 4560), "3 j 4 h");
	}
}
