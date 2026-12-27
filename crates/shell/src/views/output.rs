//! The pictures of sound outputs and microphones. Windows has none for a soundbar or for earbuds, so all of them are drawn
//! here, in one hand.
use smooth_compose::Painter;
use smooth_core::color::Color;
use smooth_core::config::{MicIcon, SoundIcon};
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};

type P = (f32, f32);

/// Draws on a grid of 24 by 24.
pub struct Pen<'a, 'p> {
    p: &'a Painter<'p>,
    o: Rect,
    k: f32,
    col: Color,
}
impl Pen<'_, '_> {
    const LINE: f32 = 1.7;
    fn at(&self, (x, y): P) -> P {
        (self.o.x + x * self.k, self.o.y + y * self.k)
    }
    fn area(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        rect(self.o.x + x * self.k, self.o.y + y * self.k, w * self.k, h * self.k)
    }
    fn dot(&self, x: f32, y: f32, r: f32) {
        let (x, y) = self.at((x, y));
        self.p.circle(x, y, r * self.k, self.col);
    }
    fn ring(&self, x: f32, y: f32, r: f32) {
        let (x, y) = self.at((x, y));
        self.p.arc(x, y, r * self.k, Self::LINE * self.k, 0.0, 1.0, self.col);
    }
    fn frame(&self, x: f32, y: f32, w: f32, h: f32, r: f32) {
        self.p.stroke(self.area(x, y, w, h), r * self.k, Self::LINE * self.k, self.col);
    }
    fn fill(&self, x: f32, y: f32, w: f32, h: f32, r: f32) {
        self.p.fill(self.area(x, y, w, h), r * self.k, self.col);
    }
    fn curve(&self, from: P, to: &[[P; 3]], thick: f32) {
        let to: Vec<[P; 3]> = to.iter().map(|c| c.map(|q| self.at(q))).collect();
        self.p.curve(self.at(from), &to, Self::LINE * thick * self.k, self.col);
    }
    fn straight(&self, a: P, b: P) {
        self.curve(a, &[[a, b, b]], 1.0);
    }
}

pub trait Picture: Copy + Default + PartialEq + 'static {
    const EACH: &'static [Self];
    fn name(self) -> &'static str;
    fn strokes(self, pen: &Pen);
    /// `size` wide, in the middle of `a`.
    fn draw(self, p: &Painter, a: Rect, size: f32, col: Color) {
        self.strokes(&Pen { p, o: a.center(size, size), k: size / 24.0, col });
    }
}

impl Picture for SoundIcon {
    const EACH: &'static [Self] = Self::ALL;
    fn name(self) -> &'static str {
        match self {
            SoundIcon::Speakers => tr("Speakers"),
            SoundIcon::Soundbar => tr("Soundbar"),
            SoundIcon::Headphones => tr("Headphones"),
            SoundIcon::Earbuds => tr("Earbuds"),
            SoundIcon::Screen => tr("Screen"),
        }
    }
    fn strokes(self, pen: &Pen) {
        match self {
            SoundIcon::Soundbar => {
                // Long and low: a driver at each end, the grille between them.
                pen.frame(0.6, 7.4, 22.8, 9.2, 3.6);
                pen.dot(5.3, 12.0, 1.9);
                pen.dot(18.7, 12.0, 1.9);
                for x in [9.6, 12.0, 14.4] {
                    pen.dot(x, 12.0, 0.75);
                }
            }
            SoundIcon::Headphones => {
                pen.curve((3.6, 14.6), &[[(3.2, 7.4), (7.0, 3.2), (12.0, 3.2)], [(17.0, 3.2), (20.8, 7.4), (20.4, 14.6)]], 1.0);
                pen.fill(2.4, 13.0, 5.0, 8.0, 2.3);
                pen.fill(16.6, 13.0, 5.0, 8.0, 2.3);
            }
            SoundIcon::Speakers => {
                pen.frame(5.2, 1.8, 13.6, 20.4, 3.4);
                pen.ring(12.0, 14.6, 3.5);
                pen.dot(12.0, 14.6, 1.1);
                pen.dot(12.0, 6.8, 1.5);
            }
            SoundIcon::Earbuds => {
                for (x, side) in [(6.9, 1.0), (17.1, -1.0)] {
                    pen.ring(x, 7.6, 3.6);
                    pen.dot(x - side * 0.2, 7.6, 1.1);
                    pen.curve((x + side * 2.6, 10.6), &[[(x + side * 2.9, 13.6), (x + side * 2.9, 16.4), (x + side * 2.7, 19.6)]], 1.35);
                }
            }
            SoundIcon::Screen => {
                pen.frame(1.6, 3.4, 20.8, 13.8, 2.8);
                pen.straight((12.0, 17.4), (12.0, 20.6));
                pen.straight((8.0, 20.8), (16.0, 20.8));
            }
        }
    }
}

impl Picture for MicIcon {
    const EACH: &'static [Self] = Self::ALL;
    fn name(self) -> &'static str {
        match self {
            MicIcon::Microphone => tr("Microphone"),
            MicIcon::Headset => tr("Headset"),
            MicIcon::Webcam => tr("Webcam"),
            MicIcon::Laptop => tr("Laptop"),
        }
    }
    fn strokes(self, pen: &Pen) {
        match self {
            MicIcon::Microphone => {
                pen.frame(8.2, 1.6, 7.6, 12.6, 3.8);
                pen.curve((4.6, 11.0), &[[(4.6, 15.2), (7.8, 18.0), (12.0, 18.0)], [(16.2, 18.0), (19.4, 15.2), (19.4, 11.0)]], 1.0);
                pen.straight((12.0, 18.0), (12.0, 21.8));
                pen.straight((8.2, 21.8), (15.8, 21.8));
            }
            MicIcon::Headset => {
                // The headphones, a little higher, with an arm to the mouth.
                pen.curve((3.6, 12.2), &[[(3.2, 5.6), (7.0, 2.0), (12.0, 2.0)], [(17.0, 2.0), (20.8, 5.6), (20.4, 12.2)]], 1.0);
                pen.fill(2.4, 10.8, 4.8, 7.4, 2.2);
                pen.fill(16.8, 10.8, 4.8, 7.4, 2.2);
                pen.curve((19.6, 17.6), &[[(19.4, 20.6), (17.2, 21.6), (13.6, 21.6)]], 1.0);
                pen.dot(12.4, 21.5, 1.8);
            }
            MicIcon::Webcam => {
                pen.ring(12.0, 9.2, 7.4);
                pen.dot(12.0, 9.2, 2.8);
                pen.straight((12.0, 16.8), (12.0, 21.6));
                pen.straight((6.8, 21.6), (17.2, 21.6));
            }
            MicIcon::Laptop => {
                pen.frame(3.8, 4.0, 16.4, 12.0, 2.4);
                pen.straight((1.6, 19.6), (22.4, 19.6));
                pen.dot(12.0, 10.0, 1.7);
            }
        }
    }
}
