//! Model **Layout** murni untuk enam elemen yang dapat digeser dan di-resize.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Element {
    Label,
    Timer,
    Start,
    Pause,
    Reset,
    Split,
}

impl Element {
    pub const ALL: [Element; 6] = [
        Element::Label,
        Element::Timer,
        Element::Start,
        Element::Pause,
        Element::Reset,
        Element::Split,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Element::Label => "Label",
            Element::Timer => "Timer",
            Element::Start => "Start",
            Element::Pause => "Pause",
            Element::Reset => "Reset",
            Element::Split => "Split",
        }
    }

    pub fn minimum(self) -> (f32, f32) {
        match self {
            Element::Label => (60.0, 24.0),
            Element::Timer => (120.0, 40.0),
            Element::Start | Element::Pause | Element::Reset | Element::Split => (56.0, 32.0),
        }
    }

    /// Kunci JSON dan selector elemen.
    pub fn key(self) -> &'static str {
        match self {
            Element::Label => "label",
            Element::Timer => "timer",
            Element::Start => "start",
            Element::Pause => "pause",
            Element::Reset => "reset",
            Element::Split => "split",
        }
    }

    pub fn index(self) -> usize {
        match self {
            Element::Label => 0,
            Element::Timer => 1,
            Element::Start => 2,
            Element::Pause => 3,
            Element::Reset => 4,
            Element::Split => 5,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Layout {
    pub label: Rect,
    pub timer: Rect,
    pub start: Rect,
    pub pause: Rect,
    pub reset: Rect,
    pub split: Rect,
}

impl Default for Layout {
    fn default() -> Self {
        Self {
            label: Rect {
                x: 390.0,
                y: 56.0,
                width: 220.0,
                height: 32.0,
            },
            timer: Rect {
                x: 250.0,
                y: 104.0,
                width: 500.0,
                height: 110.0,
            },
            start: Rect {
                x: 258.0,
                y: 384.0,
                width: 112.0,
                height: 44.0,
            },
            pause: Rect {
                x: 382.0,
                y: 384.0,
                width: 112.0,
                height: 44.0,
            },
            reset: Rect {
                x: 506.0,
                y: 384.0,
                width: 112.0,
                height: 44.0,
            },
            split: Rect {
                x: 630.0,
                y: 384.0,
                width: 112.0,
                height: 44.0,
            },
        }
    }
}

impl Layout {
    pub fn rect(&self, element: Element) -> Rect {
        match element {
            Element::Label => self.label,
            Element::Timer => self.timer,
            Element::Start => self.start,
            Element::Pause => self.pause,
            Element::Reset => self.reset,
            Element::Split => self.split,
        }
    }

    pub fn rect_mut(&mut self, element: Element) -> &mut Rect {
        match element {
            Element::Label => &mut self.label,
            Element::Timer => &mut self.timer,
            Element::Start => &mut self.start,
            Element::Pause => &mut self.pause,
            Element::Reset => &mut self.reset,
            Element::Split => &mut self.split,
        }
    }

    /// Clamp hanya tampilan; nilai tersimpan tetap sehingga layout kembali saat
    /// window diperbesar.
    pub fn clamped(&self, width: f32, height: f32) -> Self {
        let mut layout = *self;
        for element in Element::ALL {
            let (minimum_width, minimum_height) = element.minimum();
            let rect = layout.rect_mut(element);
            rect.width = rect.width.min(width).max(minimum_width.min(width));
            rect.height = rect.height.min(height).max(minimum_height.min(height));
            rect.x = rect.x.clamp(0.0, (width - rect.width).max(0.0));
            rect.y = rect.y.clamp(0.0, (height - rect.height).max(0.0));
        }
        layout
    }

    pub fn move_element(&mut self, element: Element, x: f32, y: f32, width: f32, height: f32) {
        let (minimum_width, minimum_height) = element.minimum();
        let rect = self.rect_mut(element);
        rect.width = rect.width.max(minimum_width).min(width);
        rect.height = rect.height.max(minimum_height).min(height);
        rect.x = x.clamp(0.0, (width - rect.width).max(0.0));
        rect.y = y.clamp(0.0, (height - rect.height).max(0.0));
    }

    pub fn resize_element(
        &mut self,
        element: Element,
        width: f32,
        height: f32,
        client_width: f32,
        client_height: f32,
    ) {
        let rect = self.rect_mut(element);
        let (minimum_width, minimum_height) = element.minimum();
        rect.width = width.max(minimum_width).min(client_width - rect.x);
        rect.height = height.max(minimum_height).min(client_height - rect.y);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_layout_matches_the_spec() {
        let layout = Layout::default();
        assert_eq!(
            layout.timer,
            Rect {
                x: 250.0,
                y: 104.0,
                width: 500.0,
                height: 110.0
            }
        );
        assert_eq!(layout.split.x, 630.0);
    }

    #[test]
    fn clamping_does_not_change_saved_values() {
        let saved = Layout::default();
        let clamped = saved.clamped(720.0, 480.0);

        assert_ne!(clamped, saved);
        assert_eq!(saved, Layout::default());
        assert!(clamped.split.x + clamped.split.width <= 720.0);
    }

    #[test]
    fn resize_respects_minimum_and_client_bounds() {
        let mut layout = Layout::default();
        layout.resize_element(Element::Timer, 20.0, 20.0, 1000.0, 640.0);
        assert_eq!(layout.timer.width, 120.0);
        assert_eq!(layout.timer.height, 40.0);
    }
}
