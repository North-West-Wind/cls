use std::{format, process::Command};

use regex::Regex;

use crate::common::{constant::APP_NAME, log};

pub fn load_null_sink() -> String {
	let appname = APP_NAME;
	let result = Command::new("pactl").args([
		"load-module",
		"module-null-sink",
		format!("sink_name={appname}").as_str(),
		"formats=s32le"
	]).output();

	if result.is_err() {
		return String::new();
	}

	let output = result.unwrap();
	if !output.status.success() {
		return String::new();
	}

	let result = String::from_utf8(output.stdout);
	if result.is_err() {
		return String::new();
	}
	result.unwrap().trim_end().to_string()
}

pub fn unload_module(module: &str) -> Result<(), Box<dyn std::error::Error>> {
	if module.trim().is_empty() {
		return Ok(());
	}
	let output = Command::new("pactl").args([
		"unload-module",
		module.trim()
	]).output()?;
	
	if !output.status.success() {
		log::warn(format!("Failed to unload module {}", module));
	} else {
		log::info(format!("Unloaded module {}", module));
	}
	Ok(())
}

pub fn loopback(sink: &str) -> String {
	let result = Command::new("pactl").args([
		"load-module",
		"module-loopback",
		"source=cls.monitor",
		format!("sink={sink}").as_str(),
	]).output();

	if result.is_err() {
		return String::new();
	}

	let output = result.unwrap();
	if !output.status.success() {
		return String::new();
	}

	let result = String::from_utf8(output.stdout);
	if result.is_err() {
		return String::new();
	}
	result.unwrap().trim_end().to_string()
}

pub fn unload_zombie_modules() {
	let appname = APP_NAME;
	let result = Command::new("pactl").args([
		"list",
		"modules",
		"short"
	]).output();
	
	if result.is_err() {
		log::warn(format!("Failed to unload zombie modules"));
		return;
	}
	let result = String::from_utf8(result.unwrap().stdout);
	if result.is_err() {
		log::warn(format!("Failed to parse pactl module list"));
		return;
	}
	let result = result.unwrap();
	let re = Regex::new(r"^(\d+)\s+module-[\w-]+").unwrap();
	for line in result.split("\n") {
		let matches = re.captures(line);
		if matches.is_none() {
			continue;
		}
		let matches = matches.unwrap();
		let module_num = matches.get(1);
		if module_num.is_none() {
			continue;
		}
		if line.contains(appname) {
			let _ = unload_module(module_num.unwrap().as_str());
		}
	}
}