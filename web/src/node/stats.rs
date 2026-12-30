/* What a node says of itself: its players, its processor and its memory, and the last day of it */

use std::{
	collections::VecDeque,
	time::{Duration, Instant},
};

use serde::Deserialize;

use super::Failure;

/* A node counts its processor again every 30 seconds at most: asking more often shows nothing new */
const PAUSE: Duration = Duration::from_secs(30);
/* A wrong password stays wrong for a while: asking often would only fill the log of the node */
const LONG_PAUSE: Duration = Duration::from_mins(10);
const KEPT: u32 = 24 * 3600;

/* Two answers further apart than this are not joined: the node was silent in between */
const SILENCE: u32 = 75;
const POINTS: u32 = 240;

/* These numbers are only drawn: f32 is enough */
#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub struct Stats {
	pub players: f32,
	pub playing_players: f32,
	/* In milliseconds */
	pub uptime: u64,
	pub memory: Memory,
	pub cpu: Cpu,
}

/* The memory of Java, in bytes */
#[derive(Deserialize, Clone, Copy)]
pub struct Memory {
	pub used: f32,
	pub reservable: f32,
}

/* The loads go from 0 to 1 */
#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub struct Cpu {
	pub cores: f32,
	pub system_load: f32,
	pub lavalink_load: f32,
}

/* 28 bytes, so a day of a node takes about 80 KB */
#[derive(Clone, Copy)]
pub struct Sample {
	/* Since the panel started */
	pub second: u32,
	pub playing: f32,
	pub players: f32,
	pub node_load: f32,
	pub machine_load: f32,
	pub memory: f32,
	pub memory_limit: f32,
}

pub struct Monitor {
	started: Instant,
	pub samples: VecDeque<Sample>,
	/* Nothing before the first answer */
	pub now: Option<Result<Stats, Failure>>,
}

impl Default for Monitor {
	fn default() -> Self {
		Self {
			started: Instant::now(),
			samples: VecDeque::new(),
			now: None,
		}
	}
}

impl Monitor {
	pub fn second(&self) -> u32 {
		u32::try_from(self.started.elapsed().as_secs()).unwrap_or(u32::MAX)
	}

	/* Answers how long to wait before the next request */
	pub fn receive(&mut self, answer: Result<Stats, Failure>) -> Duration {
		let second = self.second();

		if let Ok(stats) = &answer {
			self.samples.push_back(Sample {
				second,
				playing: stats.playing_players,
				players: stats.players,
				node_load: stats.cpu.lavalink_load,
				machine_load: stats.cpu.system_load,
				memory: stats.memory.used,
				memory_limit: stats.memory.reservable,
			});
		}

		while self.samples.front().is_some_and(|sample| second - sample.second > KEPT) {
			self.samples.pop_front();
		}

		let pause = match answer {
			Ok(_) | Err(Failure::Unreachable | Failure::Timeout) => PAUSE,
			Err(_) => LONG_PAUSE,
		};

		self.now = Some(answer);
		pause
	}

	/* What the charts show of the last hours. They are not empty at the start: they begin with 5 minutes, then grow */
	pub fn view(&self, hours: u32) -> View {
		let end = match self.now {
			Some(Ok(_)) => self.samples.back().map_or(0, |sample| sample.second),
			_ => self.second(),
		};

		let first = self.samples.front().map_or(end, |sample| sample.second);
		let span = (end - first).clamp(300, hours * 3600);
		let step = (span / POINTS).max(1);

		let mut points: Vec<Sample> = Vec::new();

		for sample in self.samples.iter().filter(|sample| end - sample.second <= span) {
			match points.last_mut() {
				Some(last) if last.second / step == sample.second / step => *last = *sample,
				_ => points.push(*sample),
			}
		}

		View {
			points,
			end,
			span,
			silence: SILENCE.max(step * 5 / 2),
		}
	}
}

pub struct View {
	pub points: Vec<Sample>,
	pub end: u32,
	pub span: u32,
	pub silence: u32,
}

#[cfg(test)]
mod tests {
	use super::*;

	const ANSWER: &str = r#"{"frameStats":null,"players":3,"playingPlayers":2,"uptime":90061000,
		"memory":{"free":1,"used":1288490188,"allocated":2147483648,"reservable":4294967296},
		"cpu":{"cores":8,"systemLoad":0.25,"lavalinkLoad":0.0}}"#;

	#[test]
	fn a_wrong_password_waits_longer() -> Result<(), serde_json::Error> {
		let mut monitor = Monitor::default();

		assert_eq!(monitor.receive(Ok(serde_json::from_str(ANSWER)?)), PAUSE);
		assert_eq!(monitor.receive(Err(Failure::Unreachable)), PAUSE);
		assert_eq!(monitor.receive(Err(Failure::WrongNodePassword)), LONG_PAUSE);
		assert_eq!(monitor.samples.len(), 1);

		Ok(())
	}

	#[test]
	fn a_whole_day_stays_a_light_page() -> Result<(), serde_json::Error> {
		let mut monitor = Monitor::default();
		monitor.receive(Ok(serde_json::from_str(ANSWER)?));

		let Some(sample) = monitor.samples.pop_back() else {
			return Ok(());
		};

		monitor.samples = (0..2880).map(|turn| Sample { second: turn * 30, ..sample }).collect();

		let day = monitor.view(24);
		assert!(day.points.len() <= 242);
		assert!(day.points.is_sorted_by(|one, next| next.second - one.second < day.silence));

		assert_eq!(monitor.view(1).span, 3600);
		assert_eq!(monitor.view(1).points.len(), 121);

		Ok(())
	}
}
