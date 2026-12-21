//! What the machine and Quantika are using, as the Stats popover's charts.

use crossterm::event::KeyEvent;
use ratatui::Frame;
use ratatui::layout::Rect;

use super::{Cmd, Shared, View};
use crate::modal::draw_tiles;

pub struct System;

impl View for System {
    fn key(&self) -> &'static str {
        "system"
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect, _: bool, shared: &mut Shared) {
        let usage = &shared.usage;
        let tiles = [&usage.machine[..], &usage.quantika[..]].concat();
        draw_tiles(frame, &tiles, area);
    }

    fn on_key(&mut self, _: KeyEvent, _: &mut Shared) -> Cmd {
        Cmd::None
    }
}
