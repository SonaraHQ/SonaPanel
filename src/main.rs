#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod board;
mod config;
mod fields;
mod node;
mod panel;
mod text;
mod theme;
mod widgets;

use std::sync::Arc;

use eframe::{
	NativeOptions,
	egui::ViewportBuilder,
	egui_wgpu::{WgpuConfiguration, WgpuSetupCreateNew},
	icon_data,
};
use wgpu::{DeviceDescriptor, MemoryHints};

use crate::{node::Store, panel::Panel};

fn main() -> eframe::Result {
	let icon = icon_data::from_png_bytes(theme::ICON).map_err(|error| eframe::Error::AppCreation(error.into()))?;

	// Half the memory of the default, which is made for games
	let setup = WgpuSetupCreateNew {
		device_descriptor: Arc::new(|_| DeviceDescriptor {
			memory_hints: MemoryHints::MemoryUsage,
			..DeviceDescriptor::default()
		}),
		..WgpuSetupCreateNew::without_display_handle()
	};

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
