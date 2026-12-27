//! Settings. One TOML file; anything missing or wrong falls back to its default.
use crate::color::Color;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

macro_rules! choice {
    ($(#[$m:meta])* $n:ident { $($v:ident),+ }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(rename_all = "kebab-case")]
        pub enum $n { #[default] $($v),+ }
        impl $n { pub const ALL: &'static [$n] = &[$($n::$v),+]; }
    };
}

choice!(Edge { Bottom, Top });
choice!(
    /// Which open apps the bar of a screen shows, when there is one on every screen. `MainAndOwn`: all of them on the
    /// main one, elsewhere those with a window there. `Own`: on each those with a window there; pins stay on the main one.
    AppsOn { Everywhere, MainAndOwn, Own }
);
choice!(
    /// When the bar leaves by itself.
    Hide { Never, Covered, Always }
);
choice!(
    /// Which limit of an account stands for all of them.
    Number { Fullest, Session, Week }
);
choice!(
    /// What the numbers and rings of the AI limits stand for.
    Count { Left, Used }
);
choice!(
    /// How much of the AI limits the bar shows: only rings, one inside the other, or also words.
    Detail { Rings, Numbers, Names }
);
choice!(
    /// Which news of the agents in T3 Code the pill tells: none, only when one cannot go on alone, or also when one is done.
    Agents { Off, Needed, All }
);
choice!(
    /// Where an AI account is shown.
    Seat { Bar, Panel, Hidden }
);
choice!(
    /// What the disk island tells: the space that is left, or how busy the drive is.
    DiskShows { Free, Activity }
);
choice!(Glass { Live, Wallpaper, Solid });
choice!(Theme { Dark, Light, Auto });
choice!(MotionStyle { Springy, Calm });
choice!(MotionSpeed { Normal, Relaxed, Snappy });
choice!(Clock { Auto, H24, H12 });
choice!(Size { Normal, Small, Large, Larger });
choice!(
    /// The picture of a sound output.
    SoundIcon { Speakers, Soundbar, Headphones, Earbuds, Screen }
);
choice!(
    /// The picture of a microphone.
    MicIcon { Microphone, Headset, Webcam, Laptop }
);
choice!(Engine { Google, DuckDuckGo, Bing, Brave });

impl Size {
    pub fn factor(self) -> f32 {
        match self {
            Size::Small => 0.88,
            Size::Normal => 1.0,
            Size::Large => 1.14,
            Size::Larger => 1.3,
        }
    }
}

impl Engine {
    pub fn url(self, q: &str) -> String {
        let base = match self {
            Engine::Google => "https://www.google.com/search?q=",
            Engine::DuckDuckGo => "https://duckduckgo.com/?q=",
            Engine::Bing => "https://www.bing.com/search?q=",
            Engine::Brave => "https://search.brave.com/search?q=",
        };
        format!("{base}{}", crate::search::encode(q))
    }
    pub fn name(self) -> &'static str {
        match self {
            Engine::Google => "Google",
            Engine::DuckDuckGo => "DuckDuckGo",
            Engine::Bing => "Bing",
            Engine::Brave => "Brave",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Island {
    Status,
    Pill,
    Apps,
    Memory,
    Cpu,
    Disk,
    Network,
    Ai,
    ScreenTime,
    Wallpaper,
    Tray,
    ShowDesktop,
    Launcher,
    Launcher2,
    Launcher3,
    Output,
    Input,
}

impl Island {
    pub const ALL: &'static [Island] = &[
        Island::Status,
        Island::Pill,
        Island::Apps,
        Island::Memory,
        Island::Cpu,
        Island::Disk,
        Island::Network,
        Island::Ai,
        Island::ScreenTime,
        Island::Wallpaper,
        Island::Tray,
        Island::ShowDesktop,
        Island::Launcher,
        Island::Launcher2,
        Island::Launcher3,
        Island::Output,
        Island::Input,
    ];
    /// Tiles with apps of the user's choice, which they only open.
    pub const LAUNCHERS: [Island; 3] = [Island::Launcher, Island::Launcher2, Island::Launcher3];
    /// Which of them it is, if it is one.
    pub fn launcher(self) -> Option<usize> {
        Self::LAUNCHERS.iter().position(|i| *i == self)
    }
    /// The pill and the apps are the bar itself; the rest can be switched off.
    pub fn fixed(self) -> bool {
        matches!(self, Island::Pill | Island::Apps | Island::Status)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub general: General,
    pub look: Look,
    pub bar: Bar,
    pub home: Home,
    pub search: SearchCfg,
    pub alerts: Alerts,
    pub games: Games,
    pub feeds: Feeds,
    pub ai: Ai,
    pub sound: SoundCfg,
}

/// A sound output or a microphone that a button on the bar can switch to, and its picture.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Device<I> {
    pub id: String,
    /// What Windows called it, for while it is not there.
    pub name: String,
    pub icon: I,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SoundCfg {
    /// In the order the button goes through them.
    pub outputs: Vec<Device<SoundIcon>>,
    /// The same for microphones.
    pub inputs: Vec<Device<MicIcon>>,
}
/// Give a device a picture, which also puts it on the button; `None` takes it off.
pub fn choose<I>(list: &mut Vec<Device<I>>, id: &str, name: &str, icon: Option<I>) {
    match (list.iter().position(|o| o.id == id), icon) {
        (Some(at), Some(i)) => list[at].icon = i,
        (Some(at), None) => drop(list.remove(at)),
        (None, Some(icon)) => list.push(Device { id: id.into(), name: name.into(), icon }),
        (None, None) => {}
    }
}
/// The one after the device in use, among those that are there.
pub fn next<'a, I>(list: &'a [Device<I>], now: &str, there: impl Fn(&str) -> bool) -> Option<&'a Device<I>> {
    let at = list.iter().position(|o| o.id == now).map_or(0, |i| i + 1);
    (0..list.len()).map(|i| &list[(at + i) % list.len()]).find(|o| o.id != now && there(&o.id))
}

/// The apps of one launcher.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Launcher {
    pub apps: Vec<String>,
    /// Free space between it and its neighbour on the side of the screen's edge, on top of the usual gap.
    pub distance: f32,
}
impl Launcher {
    pub const FARTHEST: f32 = 600.0;
}
impl Default for Launcher {
    fn default() -> Self {
        Self { apps: vec![], distance: 24.0 }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct General {
    /// `auto`, or the code of one of the languages in `i18n`.
    pub language: String,
    pub name: String,
    pub size: Size,
    pub replace_taskbar: bool,
    pub win_key: bool,
    pub alt_tab: bool,
    pub media_keys: bool,
    /// Win+V opens our list of copied things.
    pub clips_key: bool,
    pub clock: Clock,
    pub week_starts_monday: bool,
    pub welcomed: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    pub theme: Theme,
    pub glass: Glass,
    /// 0.3 (clear) – 0.95 (nearly solid).
    pub tint: f32,
    /// `#rrggbb`; empty follows the wallpaper.
    pub accent: String,
    pub font: String,
    pub style: MotionStyle,
    pub speed: MotionSpeed,
    pub marquee: bool,
    pub album_colour: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bar {
    pub edge: Edge,
    /// Like the taskbar of older versions of Windows: what comes before the pill in the order stands on the left, what comes
    /// after it on the right. Otherwise everything is one row in the middle.
    pub sides: bool,
    pub order: Vec<Island>,
    pub all_screens: bool,
    /// Only with a bar on every screen.
    pub apps_on: AppsOn,
    /// Open panels beside the bar without moving its islands.
    pub floating_panels: bool,
    pub hide: Hide,
    /// Only while the bar never hides.
    pub reserve_space: bool,
    /// App icon size in device-independent pixels.
    pub icon_size: f32,
    pub magnify: bool,
    pub middle_click_closes: bool,
    pub labels: bool,
    pub disk: DiskShows,
    /// App ids. `None` until the first change: then the taskbar's own pins are used.
    pub pins: Option<Vec<String>>,
    pub hidden_apps: Vec<String>,
    pub icons: BTreeMap<String, String>,
    pub start_pins: Option<Vec<String>>,
    /// Persistent notification icon identities, in the order they were pinned.
    pub tray_pins: Vec<String>,
    pub launchers: Vec<Launcher>,
}

impl Bar {
    pub fn toggle_tray_pin(&mut self, key: &str) {
        if self.tray_pins.iter().any(|k| k == key) {
            self.tray_pins.retain(|k| k != key);
        } else {
            self.tray_pins.push(key.to_owned());
            if !self.order.contains(&Island::Tray) {
                let at = self.order.iter().position(|i| *i == Island::Status).unwrap_or(0);
                self.order.insert(at, Island::Tray);
            }
        }
    }
}

impl Bar {
    /// Stand on both sides, or in the middle, in the order that suits it. The widgets keep theirs.
    pub fn set_sides(&mut self, on: bool) {
        use Island::*;
        let mut there = |i: Island| self.order.iter().position(|o| *o == i).map(|at| self.order.remove(at));
        let [apps, pill, tray, status, desktop] = [Apps, Pill, Tray, Status, ShowDesktop].map(&mut there);
        let [output, input] = [Output, Input].map(&mut there);
        let (launchers, widgets): (Vec<_>, Vec<_>) = std::mem::take(&mut self.order).into_iter().partition(|i| i.launcher().is_some());
        let mut all: Vec<Option<Island>> = vec![];
        let (launchers, widgets) = (launchers.into_iter().map(Some), widgets.into_iter().map(Some));
        if on {
            all.push(apps);
            all.extend(launchers);
            all.push(pill);
            all.extend(widgets);
            all.extend([output, input, tray, status, desktop]);
        } else {
            all.extend(widgets);
            all.extend([output, input, tray, status, pill, apps]);
            all.extend(launchers);
            all.push(desktop);
        }
        self.order = all.into_iter().flatten().collect();
        self.sides = on;
    }
    /// A new island: next to the pill on the right side, where the clock keeps its corner, or at the end of the row.
    /// Launchers go behind the apps, and the buttons for sound and microphone in front of the clock.
    pub fn add(&mut self, i: Island) {
        if self.order.contains(&i) {
            return;
        }
        let of = |i: Island| self.order.iter().position(|o| *o == i);
        let at = match i {
            Island::Output | Island::Input => of(Island::Tray).or(of(Island::Status)),
            _ if i.launcher().is_some() => self.order.iter().rposition(|o| *o == Island::Apps || o.launcher().is_some_and(|n| Some(n) < i.launcher())).map(|p| p + 1),
            Island::ShowDesktop => None,
            _ => of(Island::Pill).filter(|_| self.sides).map(|p| p + 1),
        };
        self.order.insert(at.unwrap_or(self.order.len()), i);
    }
    pub fn launcher(&self, n: usize) -> &Launcher {
        static NONE: Launcher = Launcher { apps: vec![], distance: 24.0 };
        self.launchers.get(n).unwrap_or(&NONE)
    }
    pub fn launcher_mut(&mut self, n: usize) -> &mut Launcher {
        if self.launchers.len() <= n {
            self.launchers.resize_with(n + 1, Launcher::default);
        }
        &mut self.launchers[n]
    }
    /// The apps in the launchers that are on the bar. The other apps leave them out.
    pub fn launched(&self) -> impl Iterator<Item = &String> {
        Island::LAUNCHERS.iter().enumerate().filter(|(_, i)| self.order.contains(i)).flat_map(|(n, _)| &self.launcher(n).apps)
    }
    /// Put an app into a launcher, which comes to the bar if it is not there yet.
    pub fn launch_from(&mut self, n: usize, id: &str) {
        let l = self.launcher_mut(n);
        if !l.apps.iter().any(|a| a == id) {
            l.apps.push(id.into());
        }
        self.add(Island::LAUNCHERS[n]);
    }
    pub const ICON_SIZE_MIN: f32 = 16.0;
    pub const ICON_SIZE_MAX: f32 = 32.0;
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Home {
    pub media: bool,
    pub timer: bool,
    pub stash: bool,
    pub todo: bool,
    pub notifications: bool,
    pub calendar: bool,
    pub focus_minutes: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SearchCfg {
    /// Offer to look on the web. Off, the search never leaves this PC.
    pub web: bool,
    pub engine: Engine,
    pub files: bool,
    pub recent: bool,
    /// Every app below the pins in Start; without it the search still finds them.
    pub all_apps: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Alerts {
    pub do_not_disturb: bool,
    pub in_pill: bool,
    pub codes: bool,
    pub seconds: u32,
    pub agents: Agents,
    /// Screenshots wait in the pill for a moment, to be dragged somewhere.
    pub shots: bool,
    pub muted: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Games {
    pub step_aside: bool,
    pub exes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Feeds {
    pub clipboard: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ai {
    /// Read what T3 Code knows.
    pub t3: bool,
    /// Read what the Claude app and Claude Code tell.
    pub claude: bool,
    pub codex: bool,
    /// Files with numbers of one's own.
    pub sources: Vec<String>,
    pub number: Number,
    pub count: Count,
    pub detail: Detail,
    pub warn: bool,
    /// By account. For the others see `usage::seats`.
    pub accounts: BTreeMap<String, Seat>,
}

impl Default for General {
    fn default() -> Self {
        Self {
            language: crate::i18n::AUTO.into(),
            name: String::new(),
            size: Size::Normal,
            replace_taskbar: true,
            win_key: true,
            alt_tab: true,
            media_keys: true,
            clips_key: true,
            clock: Clock::Auto,
            week_starts_monday: true,
            welcomed: false,
        }
    }
}
impl Default for Look {
    fn default() -> Self {
        Self {
            theme: Theme::Auto,
            glass: Glass::Live,
            tint: 0.62,
            accent: String::new(),
            font: String::new(),
            style: MotionStyle::Springy,
            speed: MotionSpeed::Normal,
            marquee: true,
            album_colour: true,
        }
    }
}
impl Default for Bar {
    fn default() -> Self {
        use Island::*;
        Self {
            edge: Edge::Bottom,
            sides: true,
            order: vec![Apps, Pill, Disk, Memory, Cpu, Ai, Status],
            all_screens: true,
            apps_on: AppsOn::Everywhere,
            floating_panels: false,
            hide: Hide::Never,
            reserve_space: true,
            icon_size: 26.0,
            magnify: true,
            middle_click_closes: false,
            labels: true,
            disk: DiskShows::Free,
            pins: None,
            hidden_apps: vec![],
            icons: BTreeMap::new(),
            start_pins: None,
            tray_pins: vec![],
            launchers: vec![],
        }
    }
}
impl Default for Home {
    fn default() -> Self {
        Self { media: true, timer: true, stash: true, todo: true, notifications: true, calendar: true, focus_minutes: 25 }
    }
}
impl Default for SearchCfg {
    fn default() -> Self {
        Self { web: false, engine: Engine::Google, files: true, recent: true, all_apps: true }
    }
}
impl Default for Alerts {
    fn default() -> Self {
        Self { do_not_disturb: false, in_pill: true, codes: true, seconds: 6, agents: Agents::Off, shots: true, muted: vec![] }
    }
}
impl Default for Games {
    fn default() -> Self {
        Self { step_aside: true, exes: vec![] }
    }
}
impl Default for Feeds {
    fn default() -> Self {
        Self { clipboard: true }
    }
}

impl Default for Ai {
    fn default() -> Self {
        Self { t3: true, claude: true, codex: true, sources: vec![], number: Number::Fullest, count: Count::Left, detail: Detail::Rings, warn: true, accounts: BTreeMap::new() }
    }
}
impl Ai {
    /// What to show for a limit of which this share, 0–1, is used.
    pub fn shown(&self, used: f32) -> f32 {
        match self.count {
            Count::Left => 1.0 - used,
            Count::Used => used,
        }
    }
}
impl Config {
    /// One bad value must not throw away the whole file, so each section is read on its own.
    pub fn parse(text: &str) -> Config {
        let Ok(t) = text.parse::<toml::Table>() else { return Config::default() };
        fn section<T: for<'a> Deserialize<'a> + Default + Serialize>(t: &toml::Table, k: &str) -> T {
            let Some(v) = t.get(k) else { return T::default() };
            if let Ok(x) = v.clone().try_into() {
                return x;
            }
            // Drop the keys that do not parse, keep the rest.
            let mut good = toml::Table::new();
            for (key, val) in v.as_table().into_iter().flatten() {
                let mut one = toml::Table::new();
                one.insert(key.clone(), val.clone());
                if toml::Value::Table(one).try_into::<T>().is_ok() {
                    good.insert(key.clone(), val.clone());
                }
            }
            toml::Value::Table(good).try_into().unwrap_or_default()
        }
        let mut c = Config {
            general: section(&t, "general"),
            look: section(&t, "look"),
            bar: section(&t, "bar"),
            home: section(&t, "home"),
            search: section(&t, "search"),
            alerts: section(&t, "alerts"),
            games: section(&t, "games"),
            feeds: section(&t, "feeds"),
            ai: section(&t, "ai"),
            sound: section(&t, "sound"),
        };
        c.repair();
        // Settings from before there was a choice: arrange them for the new place.
        if c.bar.sides && t.get("bar").and_then(|b| b.get("sides")).is_none() {
            c.bar.set_sides(true);
        }
        c
    }
    /// Does anything need the notifications of other programs? If not, nobody reads them.
    pub fn reads_notifications(&self) -> bool {
        self.home.notifications || self.alerts.in_pill || self.alerts.codes
    }
    pub fn repair(&mut self) {
        // A language this version does not have, from a newer one or a typo, follows the system.
        if crate::i18n::find(&self.general.language).is_none() {
            self.general.language = crate::i18n::AUTO.into();
        }
        let mut seen = std::collections::HashSet::new();
        self.bar.order.retain(|i| seen.insert(*i));
        for (must, at) in [(Island::Pill, self.bar.order.len() / 2), (Island::Status, 0), (Island::Apps, usize::MAX)] {
            if !self.bar.order.contains(&must) {
                self.bar.order.insert(at.min(self.bar.order.len()), must);
            }
        }
        for l in &mut self.bar.launchers {
            l.distance = if l.distance.is_finite() { l.distance.clamp(0.0, Launcher::FARTHEST) } else { 0.0 };
        }
        self.look.tint = if self.look.tint.is_finite() { self.look.tint.clamp(0.3, 0.95) } else { 0.62 };
        self.bar.icon_size = if self.bar.icon_size.is_finite() { self.bar.icon_size.clamp(Bar::ICON_SIZE_MIN, Bar::ICON_SIZE_MAX).round() } else { 26.0 };
        if !matches!(self.look.accent.as_str(), "" | "windows") && Color::parse(&self.look.accent).is_none() {
            self.look.accent.clear();
        }
        self.alerts.seconds = self.alerts.seconds.clamp(2, 60);
        self.home.focus_minutes = self.home.focus_minutes.clamp(1, 240);
    }
    pub fn load(path: &Path) -> Config {
        let Some(t) = crate::store::read(path) else { return Config::default() };
        if t.parse::<toml::Table>().is_err() {
            // A slip made by hand would otherwise be lost for good with the next change.
            let _ = std::fs::copy(path, path.with_extension("broken.toml"));
        }
        Config::parse(&t)
    }
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let text = toml::to_string_pretty(self).map_err(std::io::Error::other)?;
        crate::store::write_atomic(path, text.as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn middle_click_keeps_the_old_default_and_remembers_the_choice() {
        let mut c = Config::parse("[bar]\nmagnify = false");
        assert!(!c.bar.middle_click_closes);
        c.bar.middle_click_closes = true;
        let saved = Config::parse(&toml::to_string_pretty(&c).unwrap());
        assert!(saved.bar.middle_click_closes);
        assert!(!saved.bar.magnify);
    }

    #[test]
    fn round_trip() {
        let mut c = Config::default();
        c.bar.icons.insert("app".into(), "C:\\x.png".into());
        c.bar.pins = Some(vec!["a".into()]);
        assert!(!Config::parse("[bar]\nall_screens = false").bar.floating_panels);
        c.bar.floating_panels = true;
        assert!(!c.bar.order.contains(&Island::ShowDesktop));
        c.bar.order.push(Island::ShowDesktop);
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }

    #[test]
    fn tray_pins_keep_their_order_and_their_place_on_the_bar() {
        let mut c = Config::parse("[bar]\nsides = false\norder = [\"status\", \"pill\", \"apps\"]");
        assert!(c.bar.tray_pins.is_empty() && !c.bar.order.contains(&Island::Tray));
        c.bar.toggle_tray_pin("app:chat:1");
        c.bar.toggle_tray_pin("guid:2222");
        assert_eq!(c.bar.tray_pins, ["app:chat:1", "guid:2222"]);
        assert!(c.bar.order.windows(2).any(|pair| pair == [Island::Tray, Island::Status]));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        c.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(c.bar.tray_pins, ["guid:2222"]);
        c.bar.order.rotate_left(1);
        c.bar.toggle_tray_pin("guid:2222");
        c.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(c.bar.order.last(), Some(&Island::Tray));
        assert_eq!(c.bar.order.iter().filter(|i| **i == Island::Tray).count(), 1);
    }
    #[test]
    fn apps_stand_left_and_the_clock_right() {
        use Island::*;
        let mut c = Config::parse("[bar]\norder = [\"disk\", \"tray\", \"status\", \"pill\", \"apps\", \"network\", \"show-desktop\", \"ai\"]");
        assert_eq!(c.bar.order, [Apps, Pill, Disk, Network, Ai, Tray, Status, ShowDesktop]);
        // An order somebody has chosen stays.
        c.bar.order.swap(2, 6);
        let again = Config::parse(&toml::to_string_pretty(&c).unwrap());
        assert_eq!(again.bar.order, c.bar.order);
        c.bar.set_sides(true);
        c.bar.add(Cpu);
        assert_eq!(c.bar.order[..3], [Apps, Pill, Cpu]);
        let n = c.bar.order.len();
        c.bar.set_sides(false);
        assert_eq!((c.bar.order.len(), &c.bar.order[n - 5..]), (n, &[Tray, Status, Pill, Apps, ShowDesktop][..]));
        assert!(!Config::parse(&toml::to_string_pretty(&c).unwrap()).bar.sides);
        let mut d = Config::default();
        d.bar.set_sides(true);
        assert_eq!(d, Config::default());
    }
    #[test]
    fn launchers_and_outputs_are_kept() {
        use Island::*;
        let mut c = Config::default();
        c.bar.launch_from(1, "mail");
        c.bar.launch_from(0, "notes");
        c.bar.launch_from(0, "notes");
        c.bar.launcher_mut(0).distance = 80.0;
        c.bar.add(Output);
        c.bar.add(Input);
        assert_eq!(c.bar.order, [Apps, Launcher, Launcher2, Pill, Disk, Memory, Cpu, Ai, Output, Input, Status]);
        assert_eq!((c.bar.launcher(0).apps.len(), c.bar.launcher(2).apps.len()), (1, 0));
        assert_eq!(c.bar.launched().collect::<Vec<_>>(), ["notes", "mail"]);
        // A launcher that is not on the bar gives its apps back.
        c.bar.order.retain(|i| *i != Launcher2);
        assert_eq!(c.bar.launched().collect::<Vec<_>>(), ["notes"]);
        c.bar.add(Launcher2);
        choose(&mut c.sound.outputs, "a", "Soundbar", Some(SoundIcon::Soundbar));
        choose(&mut c.sound.outputs, "b", "Headphones", Some(SoundIcon::Speakers));
        choose(&mut c.sound.outputs, "b", "Headphones", Some(SoundIcon::Headphones));
        choose(&mut c.sound.outputs, "c", "TV", Some(SoundIcon::Screen));
        choose(&mut c.sound.inputs, "m", "Desk", Some(MicIcon::Microphone));
        choose(&mut c.sound.inputs, "h", "Head", Some(MicIcon::Headset));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        let next = |now: &str, gone: &str| super::next(&c.sound.outputs, now, |id| id != gone).map(|o| o.id.clone());
        assert_eq!([next("a", ""), next("c", ""), next("a", "b"), next("elsewhere", "")], [Some("b"), Some("a"), Some("c"), Some("a")].map(|o| o.map(String::from)));
        choose(&mut c.sound.outputs, "b", "", None);
        choose(&mut c.sound.outputs, "c", "", None);
        assert_eq!((c.sound.outputs.len(), super::next(&c.sound.outputs, "a", |_| true)), (1, None));
        c.bar.set_sides(false);
        assert_eq!(c.bar.order[c.bar.order.len() - 4..], [Pill, Apps, Launcher, Launcher2]);
        assert_eq!(Config::parse("[[bar.launchers]]\ndistance = 9000.0\n").bar.launcher(0).distance, 600.0);
    }
    #[test]
    fn languages_round_trip() {
        for lang in ["auto", "en", "pl", "ru"] {
            let c = Config::parse(&format!("[general]\nlanguage = \"{lang}\"\n"));
            assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
            assert_eq!(c.general.language, lang);
        }
        assert_eq!(Config::parse("[general]\nlanguage = \"unknown\"\n").general.language, "auto");
    }
    #[test]
    fn one_bad_value_costs_one_value() {
        let c = Config::parse("[look]\ntint = \"lots\"\nglass = \"solid\"\n[general]\nname = \"Ola\"\nsize = \"gigantic\"\n[bar]\norder = [\"cpu\", \"cpu\"]\n");
        assert_eq!((c.look.glass, c.look.tint, c.general.name.as_str(), c.general.size), (Glass::Solid, 0.62, "Ola", Size::Normal));
        for must in [Island::Pill, Island::Apps, Island::Status] {
            assert_eq!(c.bar.order.iter().filter(|i| **i == must).count(), 1);
        }
        assert_eq!(Config::parse("not toml ["), Config::default());
    }
    #[test]
    fn limits_count_down_unless_told_otherwise() {
        let ai = |s: &str| Config::parse(s).ai;
        assert_eq!((ai("").shown(0.25), ai("[ai]\ncount = \"used\"\n").shown(0.25)), (0.75, 0.25));
    }
    #[test]
    fn a_broken_file_is_kept() {
        let p = std::env::temp_dir().join(format!("smooth-{}.toml", std::process::id()));
        std::fs::write(&p, "[look\ntint = 0.5").unwrap();
        assert_eq!(Config::load(&p), Config::default());
        let copy = p.with_extension("broken.toml");
        assert_eq!(std::fs::read_to_string(&copy).unwrap(), "[look\ntint = 0.5");
        let _ = (std::fs::remove_file(p), std::fs::remove_file(copy));
    }
    #[test]
    fn values_are_clamped() {
        let c = Config::parse("[look]\ntint = 9.0\naccent = \"red\"\n[alerts]\nseconds = 0\n");
        assert_eq!((c.look.tint, c.look.accent.as_str(), c.alerts.seconds), (0.95, "", 2));
        assert_eq!(Config::parse("[look]\naccent = \"windows\"\n").look.accent, "windows");
    }
}
