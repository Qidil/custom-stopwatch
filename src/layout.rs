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

    /// Empat tombol aksi, yaitu semua elemen kecuali Label dan Timer.
    pub fn is_action(self) -> bool {
        !matches!(self, Element::Label | Element::Timer)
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
        self.clamped_with_bottom_limit(width, height, height)
    }

    /// `bottom_limit` hanya berlaku untuk empat tombol aksi, sehingga Label dan
    /// Timer tetap bebas ditempatkan pengguna. Tinggi tombol juga dipotong agar
    /// elemen tidak pernah melewati batas, bukan hanya posisinya.
    pub fn clamped_with_bottom_limit(&self, width: f32, height: f32, bottom_limit: f32) -> Self {
        let mut layout = *self;
        for element in Element::ALL {
            let (minimum_width, minimum_height) = element.minimum();
            let rect = layout.rect_mut(element);
            rect.width = rect.width.min(width).max(minimum_width.min(width));
            rect.x = rect.x.clamp(0.0, (width - rect.width).max(0.0));
            let limit = if element.is_action() {
                bottom_limit.min(height)
            } else {
                height
            };
            // Tinggi dipotong terhadap batas, bukan terhadap ruang sisa, supaya
            // tombol tidak pernah gepeng menjadi nol.
            rect.height = rect.height.min(limit).max(minimum_height.min(limit));
            rect.y = rect.y.clamp(0.0, (limit - rect.height).max(0.0));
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

    /// Tetapkan rect penuh dari panel Layout. Nilai di-clamp ke minimum elemen
    /// dan `bottom_limit`, sehingga hasil ketikan tidak pernah berbeda dari yang
    /// dirender. Validasi angka dilakukan pemanggil karena input teks tidak
    /// selalu menghasilkan angka.
    pub fn set_rect(
        &mut self,
        element: Element,
        rect: Rect,
        client_width: f32,
        client_height: f32,
        bottom_limit: f32,
    ) {
        let (minimum_width, minimum_height) = element.minimum();
        let target = self.rect_mut(element);
        let limit = if element.is_action() {
            bottom_limit.min(client_height)
        } else {
            client_height
        };
        target.width = rect.width.max(minimum_width).min(client_width);
        target.height = rect.height.max(minimum_height).min(limit);
        target.x = rect.x.clamp(0.0, (client_width - target.width).max(0.0));
        target.y = rect.y.clamp(0.0, (limit - target.height).max(0.0));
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

    #[test]
    fn action_buttons_stay_above_the_keycap_limit() {
        let saved = Layout::default();
        let clamped = saved.clamped_with_bottom_limit(720.0, 480.0, 376.0);

        for element in [
            Element::Start,
            Element::Pause,
            Element::Reset,
            Element::Split,
        ] {
            let rect = clamped.rect(element);
            assert!(
                rect.y + rect.height <= 376.0,
                "{element:?} menimpa area Keycap"
            );
        }
        assert_eq!(
            saved,
            Layout::default(),
            "nilai tersimpan tidak boleh berubah"
        );
    }

    #[test]
    fn bottom_limit_does_not_move_label_or_timer() {
        let saved = Layout::default();
        let clamped = saved.clamped_with_bottom_limit(1000.0, 640.0, 376.0);

        assert_eq!(clamped.label, saved.label);
        assert_eq!(clamped.timer, saved.timer);
    }

    #[test]
    fn a_tall_action_button_is_shrunk_to_the_keycap_limit() {
        let mut layout = Layout::default();
        layout.start.height = 400.0;
        layout.start.y = 0.0;

        let clamped = layout.clamped_with_bottom_limit(720.0, 480.0, 376.0);

        assert!(
            clamped.start.y + clamped.start.height <= 376.0,
            "tombol tinggi masih menimpa area Keycap"
        );
    }

    #[test]
    fn a_button_pushed_against_the_limit_is_shrunk_not_moved_out() {
        let mut layout = Layout::default();
        layout.start.y = 300.0;
        layout.start.height = 400.0;

        let clamped = layout.clamped_with_bottom_limit(720.0, 480.0, 376.0);

        assert!(clamped.start.y + clamped.start.height <= 376.0);
        assert!(clamped.start.y >= 0.0);
    }

    #[test]
    fn set_rect_applies_the_typed_value() {
        let mut layout = Layout::default();
        layout.set_rect(
            Element::Timer,
            Rect {
                x: 100.0,
                y: 120.0,
                width: 300.0,
                height: 90.0,
            },
            1000.0,
            640.0,
            640.0,
        );

        assert_eq!(
            layout.timer,
            Rect {
                x: 100.0,
                y: 120.0,
                width: 300.0,
                height: 90.0
            }
        );
    }

    #[test]
    fn set_rect_clamps_to_the_minimum_size() {
        let mut layout = Layout::default();
        layout.set_rect(
            Element::Label,
            Rect {
                x: 0.0,
                y: 0.0,
                width: 10.0,
                height: 5.0,
            },
            1000.0,
            640.0,
            640.0,
        );

        assert_eq!(layout.label.width, 60.0);
        assert_eq!(layout.label.height, 24.0);
    }

    #[test]
    fn set_rect_keeps_the_element_inside_the_client_area() {
        let mut layout = Layout::default();
        layout.set_rect(
            Element::Start,
            Rect {
                x: 900.0,
                y: 600.0,
                width: 400.0,
                height: 400.0,
            },
            720.0,
            480.0,
            376.0,
        );

        assert!(layout.start.x + layout.start.width <= 720.0);
        assert!(
            layout.start.y + layout.start.height <= 376.0,
            "tombol aksi tidak boleh melewati batas Keycap"
        );
    }

    #[test]
    fn set_rect_leaves_label_and_timer_free_of_the_keycap_limit() {
        let mut layout = Layout::default();
        layout.set_rect(
            Element::Timer,
            Rect {
                x: 0.0,
                y: 400.0,
                width: 200.0,
                height: 200.0,
            },
            720.0,
            480.0,
            376.0,
        );

        // Timer hanya di-clamp ke client area, tidak ke batas Keycap.
        assert!(layout.timer.y + layout.timer.height <= 480.0);
        assert!(
            layout.timer.y + layout.timer.height > 376.0,
            "batas Keycap tidak boleh berlaku untuk Timer"
        );
    }
}
