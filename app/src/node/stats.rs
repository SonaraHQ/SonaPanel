//! What a node says of itself: its players, its memory and its processor, and the last hour of it.

use std::{
	collections::VecDeque,
	time::{Duration, Instant},
};

use serde::Deserialize;

use super::Failure;

/// A node counts its processor again every 30 seconds at most: asking more often shows nothing new
const PAUSE: Duration = Duration::from_secs(30);
const KEPT: Duration = Duration::from_hours(1);

/// These numbers are only drawn, and `f32` is what the drawing takes
#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub struct Stats {
	pub players: f32,
	pub playing_players: f32,
	/// In milliseconds
	pub uptime: u64,
	pub memory: Memory,
	pub cpu: Cpu,
}

/// The memory of Java, in bytes
#[derive(Deserialize, Clone, Copy)]
pub struct Memory {
	pub used: f32,
	pub reservable: f32,
}

/// The loads go from 0 to 1
#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub struct Cpu {
	pub cores: f32,
	pub system_load: f32,
	pub lavalink_load: f32,
}

#[derive(Default)]
pub struct Monitor {
	pub samples: VecDeque<(Instant, Stats)>,
	pub failure: Option<Failure>,
	/// Nothing while a request is on its way, or once the node refused one
	next: Option<Instant>,
}

impl Monitor {
	pub fn ask_now(&mut self) {
		self.next = Some(Instant::now());
	}

	/// The time left before the next request, or zero once, when it has to leave
	pub fn wait(&mut self) -> Option<Duration> {
		let left = self.next?.saturating_duration_since(Instant::now());

		if left.is_zero() {
			self.next = None;
		}

		Some(left)
	}

	pub fn receive(&mut self, answer: Result<Stats, Failure>) {
		let now = Instant::now();

		self.failure = match answer {
			Ok(stats) => {
				self.samples.push_back((now, stats));
				None
			}
			Err(failure) => Some(failure),
		};

		while self.samples.front().is_some_and(|(at, _)| now.duration_since(*at) > KEPT) {
			self.samples.pop_front();
		}

		// A wrong password stays wrong: asking again would only fill the log of the node
		if matches!(self.failure, None | Some(Failure::Unreachable | Failure::Timeout)) {
			self.next = Some(now + PAUSE);
		}
	}

	/// The last numbers, nothing when the node stopped answering
	pub fn now(&self) -> Option<&Stats> {
		match self.failure {
			None => self.samples.back().map(|(_, stats)| stats),
			Some(_) => None,
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	const ANSWER: &str = r#"{"frameStats":null,"players":3,"playingPlayers":2,"uptime":90061000,
		"memory":{"free":1,"used":1288490188,"allocated":2147483648,"reservable":4294967296},
		"cpu":{"cores":8,"systemLoad":0.25,"lavalinkLoad":0.0}}"#;

	#[test]
	fn a_node_that_stops_is_asked_again() -> Result<(), serde_json::Error> {
		let mut monitor = Monitor::default();

		monitor.receive(Ok(serde_json::from_str(ANSWER)?));
		assert!(monitor.now().is_some_and(|stats| stats.uptime == 90_061_000));

		monitor.receive(Err(Failure::Unreachable));
		assert!(monitor.now().is_none());
		assert_eq!(monitor.samples.len(), 1);
		assert!(monitor.wait().is_some_and(|left| left > Duration::from_secs(29)));

		Ok(())
	}

	#[test]
	fn a_wrong_password_is_not_sent_again() {
		let mut monitor = Monitor::default();

		monitor.receive(Err(Failure::WrongNodePassword));
		assert!(monitor.wait().is_none());

		monitor.ask_now();
		assert!(monitor.wait().is_some_and(|left| left.is_zero()));
		assert!(monitor.wait().is_none());
	}
}
