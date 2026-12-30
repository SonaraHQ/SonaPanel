#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod node;
mod text;
mod ui;

use std::sync::Arc;

use eframe::{
	NativeOptions,
	egui::ViewportBuilder,
	egui_wgpu::{WgpuConfiguration, WgpuSetupCreateNew},
	icon_data,
};
use wgpu::MemoryHints;

use crate::{
	node::Store,
	ui::{panel::Panel, theme},
};

const MEGABYTE: u64 = 1024 * 1024;

fn main() -> eframe::Result {
	let icon = icon_data::from_png_bytes(theme::ICON).map_err(|error| eframe::Error::AppCreation(error.into()))?;

	let mut setup = WgpuSetupCreateNew::without_display_handle();
	let usual = Arc::clone(&setup.device_descriptor);

	// The defaults are made for games: blocks of 128 MB, and room for a million textures and buffers
	setup.device_descriptor = Arc::new(move |adapter| {
		let mut device = usual(adapter);

		device.memory_hints = MemoryHints::Manual {
			suballocated_device_memory_block_size: 4 * MEGABYTE..8 * MEGABYTE,
		};
		device.required_limits.max_non_sampler_bindings = 4096;

		device
	});

	let options = NativeOptions {
		viewport: ViewportBuilder::default()
			.with_inner_size([1180.0, 800.0])
			.with_min_inner_size([860.0, 560.0])
			.with_icon(Arc::new(icon))
			.with_app_id("dev.sonarahq.sonapanel"),
		wgpu_options: WgpuConfiguration {
			wgpu_setup: setup.into(),
			..WgpuConfiguration::default()
		},
		centered: true,
		..NativeOptions::default()
	};

	eframe::run_native(
		"SonaPanel",
		options,
		Box::new(|creation| Ok(Box::new(Panel::new(&creation.egui_ctx, Store::open()?)))),
	)
}
