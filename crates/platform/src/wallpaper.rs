//! The desktop picture: which it is, what it looks like, and changing it.
use crate::image::{self, Pixels};
use crate::util::{take, thread};
use crate::Post;
use windows::core::*;
use windows::Win32::Foundation::{RECT, WAIT_OBJECT_0};
use windows::Win32::System::Com::*;
use windows::Win32::System::Registry::*;
use windows::Win32::System::Threading::{CreateEventW, WaitForSingleObject, INFINITE};
use windows::Win32::UI::Shell::*;

fn desktop() -> Result<IDesktopWallpaper> {
    unsafe { CoCreateInstance(&DesktopWallpaper, None, CLSCTX_ALL) }
}

/// The screen at a point of the desktop, by the name this interface has for it.
fn monitor(d: &IDesktopWallpaper, x: i32, y: i32) -> Option<HSTRING> {
    unsafe {
        let all: Vec<HSTRING> = (0..d.GetMonitorDevicePathCount().ok()?).filter_map(|i| Some(HSTRING::from(take(d.GetMonitorDevicePathAt(i).ok()?)))).collect();
        let rects: Vec<RECT> = all.iter().map(|m| d.GetMonitorRECT(m).unwrap_or_default()).collect();
        rects.iter().position(|r| holds(r, x, y)).map(|i| all[i].clone())
    }
}
fn holds(r: &RECT, x: i32, y: i32) -> bool {
    x >= r.left && x < r.right && y >= r.top && y < r.bottom
}

/// The picture shown at a point of the desktop, or a plain colour if there is none.
pub enum Picture {
    File(String),
    Colour(u8, u8, u8),
}
pub fn current(x: i32, y: i32) -> Picture {
    let read = || -> Result<Picture> {
        unsafe {
            let d = desktop()?;
            let mut path = monitor(&d, x, y).and_then(|m| d.GetWallpaper(&m).ok()).map(take).unwrap_or_default();
            if path.is_empty() {
                path = d.GetWallpaper(PCWSTR::null()).map(take).unwrap_or_default();
            }
            if !path.is_empty() && std::path::Path::new(&path).is_file() {
                return Ok(Picture::File(path));
            }
            // Live wallpapers leave a copy of a frame here, and so does Windows itself.
            if let Some(a) = std::env::var_os("APPDATA") {
                let p = std::path::Path::new(&a).join(r"Microsoft\Windows\Themes\TranscodedWallpaper");
                if !path.is_empty() && p.is_file() {
                    return Ok(Picture::File(p.to_string_lossy().into_owned()));
                }
            }
            let c = d.GetBackgroundColor()?.0;
            Ok(Picture::Colour(c as u8, (c >> 8) as u8, (c >> 16) as u8))
        }
    };
    read().unwrap_or(Picture::Colour(20, 22, 30))
}

/// The desktop at `w`×`h`, cropped the way Windows fills the screen.
pub fn pixels(p: &Picture, w: u32, h: u32) -> Pixels {
    let plain = |r: u8, g: u8, b: u8| Pixels { w, h, bgra: [b, g, r, 255].repeat((w * h) as usize) };
    match p {
        Picture::Colour(r, g, b) => plain(*r, *g, *b),
        Picture::File(f) => match image::load(f, w.max(h) * 2) {
            Ok(i) => crop(&i, w, h),
            Err(_) => plain(20, 22, 30),
        },
    }
}
fn crop(i: &Pixels, w: u32, h: u32) -> Pixels {
    let k = (w as f32 / i.w as f32).max(h as f32 / i.h as f32);
    let (sw, sh) = ((w as f32 / k) as u32, (h as f32 / k) as u32);
    let (x, y) = ((i.w - sw.min(i.w)) / 2, (i.h - sh.min(i.h)) / 2);
    let mut out = Vec::with_capacity((w * h * 4) as usize);
    for r in 0..h {
        let sy = (y + (r as f32 / k) as u32).min(i.h - 1);
        for c in 0..w {
            let sx = (x + (c as f32 / k) as u32).min(i.w - 1);
            let at = ((sy * i.w + sx) * 4) as usize;
            out.extend_from_slice(&i.bgra[at..at + 4]);
        }
    }
    Pixels { w, h, bgra: out }
}

/// A piece of the desktop, `x`, `y`, `w`, `h`, of a screen of `all` pixels. It is to lie on the real one without a seam, so it is
/// placed more exactly than `pixels` does it.
pub fn piece(p: &Picture, all: (u32, u32), at: [u32; 4]) -> Pixels {
    match p {
        Picture::File(f) => match image::load(f, all.0.max(all.1) * 2) {
            Ok(i) if i.w > 0 && i.h > 0 => cut(&i, all, at),
            _ => pixels(&Picture::Colour(20, 22, 30), at[2], at[3]),
        },
        colour => pixels(colour, at[2], at[3]),
    }
}
fn cut(i: &Pixels, all: (u32, u32), [x, y, w, h]: [u32; 4]) -> Pixels {
    let k = (all.0 as f32 / i.w as f32).max(all.1 as f32 / i.h as f32);
    // The two pixels of the picture that one of the screen lies between, and how close it is to the second.
    let between = |n: u32, all: u32, len: u32| {
        let at = ((n as f32 + 0.5 - all as f32 / 2.0) / k + len as f32 / 2.0 - 0.5).clamp(0.0, (len - 1) as f32);
        (at as usize, (at as usize + 1).min(len as usize - 1), at.fract())
    };
    let columns: Vec<_> = (x..x + w).map(|c| between(c, all.0, i.w)).collect();
    let mut out = Vec::with_capacity((w * h * 4) as usize);
    for r in y..y + h {
        let (y0, y1, fy) = between(r, all.1, i.h);
        for &(x0, x1, fx) in &columns {
            for c in 0..4 {
                let of = |x: usize, y: usize| i.bgra[(y * i.w as usize + x) * 4 + c] as f32;
                let (top, bottom) = (of(x0, y0) * (1.0 - fx) + of(x1, y0) * fx, of(x0, y1) * (1.0 - fx) + of(x1, y1) * fx);
                out.push((top * (1.0 - fy) + bottom * fy).round() as u8);
            }
        }
    }
    Pixels { w, h, bgra: out }
}

/// Reports possible wallpaper changes. Slideshow changes are not broadcast reliably, but Windows writes
/// them to this registry key.
pub fn watch(post: Post<()>) {
    thread("desktop", move || unsafe {
        let mut k = HKEY::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, w!(r"Control Panel\Desktop"), None, KEY_NOTIFY, &mut k).is_err() {
            return;
        }
        let Ok(e) = CreateEventW(None, false, false, None) else { return };
        let arm = || RegNotifyChangeKeyValue(k, false, REG_NOTIFY_CHANGE_LAST_SET, Some(e), true).is_ok();
        if !arm() {
            return;
        }
        while WaitForSingleObject(e, INFINITE) == WAIT_OBJECT_0 {
            // One change is written in several steps, so wait for it to settle.
            loop {
                if !arm() {
                    return;
                }
                if WaitForSingleObject(e, 500) != WAIT_OBJECT_0 {
                    break;
                }
            }
            post(());
        }
    });
}

/// Change the picture of the screen at that point only.
pub fn set(path: &str, x: i32, y: i32) -> bool {
    let change = |d: IDesktopWallpaper| match monitor(&d, x, y) {
        Some(m) => unsafe { d.SetWallpaper(&m, &HSTRING::from(path)) },
        None => unsafe { d.SetWallpaper(PCWSTR::null(), &HSTRING::from(path)) },
    };
    desktop().and_then(change).is_ok()
}

/// Pictures to choose from: next to the current one, in Pictures\Wallpapers, and the ones that come with Windows.
pub fn choices(max: usize) -> Vec<String> {
    let mut dirs = vec![];
    if let Picture::File(f) = current(0, 0) {
        dirs.extend(std::path::Path::new(&f).parent().filter(|p| !p.ends_with("Themes")).map(|p| p.to_path_buf()));
    }
    if let Some(h) = std::env::var_os("USERPROFILE") {
        dirs.push(std::path::Path::new(&h).join(r"Pictures\Wallpapers"));
    }
    if let Some(w) = std::env::var_os("WINDIR") {
        let web = std::path::Path::new(&w).join(r"Web\Wallpaper");
        dirs.extend(std::fs::read_dir(web).into_iter().flatten().flatten().map(|d| d.path()));
    }
    let mut out: Vec<String> = vec![];
    for d in dirs {
        let mut v: Vec<_> = std::fs::read_dir(d)
            .into_iter()
            .flatten()
            .flatten()
            .map(|f| f.path())
            .filter(|p| p.extension().is_some_and(|e| ["jpg", "jpeg", "png", "bmp", "webp", "jxl"].contains(&e.to_string_lossy().to_lowercase().as_str())))
            .map(|p| p.to_string_lossy().into_owned())
            .collect();
        v.sort();
        for p in v {
            if !out.contains(&p) {
                out.push(p);
            }
        }
    }
    out.truncate(max);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_piece_lies_where_it_is_on_the_screen() {
        // Every pixel tells where it is.
        let picture = |w: u32, h: u32| Pixels { w, h, bgra: (0..h).flat_map(|y| (0..w).flat_map(move |x| [x as u8, y as u8, 0, 255])).collect() };
        let at = |p: &Pixels, x: u32, y: u32| p.bgra[((y * p.w + x) * 4) as usize..][..2].to_vec();
        let same = cut(&picture(100, 60), (100, 60), [0, 50, 100, 10]);
        assert_eq!((same.w, same.h, at(&same, 0, 0), at(&same, 99, 9)), (100, 10, vec![0, 50], vec![99, 59]));
        // Too wide for the screen: as much is missing at the left as at the right.
        let wide = cut(&picture(100, 60), (80, 60), [0, 0, 80, 60]);
        assert_eq!((at(&wide, 0, 0), at(&wide, 79, 59)), (vec![10, 0], vec![89, 59]));
        // Twice the size, and a picture that is a pixel short.
        let large = cut(&picture(50, 30), (100, 60), [0, 58, 100, 2]);
        assert_eq!((at(&large, 0, 1), at(&large, 99, 1), at(&large, 50, 1)), (vec![0, 29], vec![49, 29], vec![25, 29]));
        assert_eq!(cut(&picture(99, 60), (100, 60), [0, 0, 100, 60]).bgra.len(), 100 * 60 * 4);
        let plain = piece(&Picture::Colour(1, 2, 3), (100, 60), [0, 50, 100, 10]);
        assert_eq!((plain.w, plain.h, &plain.bgra[..4]), (100, 10, &[3, 2, 1, 255][..]));
    }
    #[test]
    fn a_point_belongs_to_one_screen() {
        // A main screen above two others, as Windows numbers the desktop.
        let screens = [(0, 0, 2560, 1440), (-640, 1440, 1280, 2520), (1280, 1440, 3200, 2520)].map(|(left, top, right, bottom)| RECT { left, top, right, bottom });
        let at = |x, y| screens.iter().enumerate().filter(|(_, r)| holds(r, x, y)).map(|(n, _)| n).collect::<Vec<_>>();
        assert_eq!([at(1280, 720), at(320, 1980), at(2240, 1980)], [[0], [1], [2]]);
        assert_eq!((at(1279, 1440), at(1280, 1440)), (vec![1], vec![2]), "the edge between two screens");
        assert!(at(-700, 0).is_empty());
    }
}
