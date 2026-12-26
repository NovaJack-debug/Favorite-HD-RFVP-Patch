//! A native RFVP tab above the script's two pages. Do not repurpose VM
//! variables, graph slots, hit masks, or the 32 text slots used for dialogue.
use super::*;
#[path = "interface_skin.rs"]
mod skin;
#[path = "interface_text.rs"]
mod text;
use crate::subsystem::resources::texture::steam_ui::prefs::{self, Settings, Style};
use text::{Atlas, Question};
use winit::{
    event::{MouseButton, WindowEvent},
    keyboard::{Key, NamedKey},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Layout {
    Stars,
    Trilogy,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Rect(i32, i32, i32, i32);
impl Rect {
    fn has(self, (x, y): (i32, i32)) -> bool {
        x >= self.0 && x < self.0 + self.2 && y >= self.1 && y < self.1 + self.3
    }
    fn center(self) -> (i32, i32) {
        (self.0 + self.2 / 2, self.1 + self.3 / 2)
    }
}
impl Layout {
    fn tabs(self) -> [Rect; 3] {
        match self {
            Self::Stars => [
                Rect(520, 20, 135, 30),
                Rect(675, 20, 225, 30),
                Rect(920, 20, 135, 30),
            ],
            Self::Trilogy => [
                Rect(110, 20, 250, 30),
                Rect(370, 20, 330, 30),
                Rect(710, 20, 250, 30),
            ],
        }
    }
    fn identify(width: u16, height: u16) -> Option<Self> {
        match (width, height) {
            (1500, 855 | 885) => Some(Self::Stars),
            (1740, 1128) => Some(Self::Trilogy),
            _ => None,
        }
    }
}
// Match the general page's column pitch and its order. The preview stays
// over the actual sample window printed on the sheet in each edition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Column {
    Font,
    Size,
    Menu,
    Preview,
}
impl Column {
    fn label(self) -> &'static str {
        match self {
            Self::Font => "字体设置",
            Self::Size => "字号设置",
            Self::Menu => "菜单样式",
            Self::Preview => "效果预览",
        }
    }
}
const COLUMNS: [Column; 4] = [Column::Font, Column::Size, Column::Menu, Column::Preview];
struct OptionRow {
    column: Column,
    second: bool,
    label: &'static str,
    hint: [&'static str; 2],
}
use Column::*;
const ROWS: [OptionRow; 6] = [
    OptionRow {
        column: Font,
        second: false,
        label: "界面字体跟随正文",
        hint: ["更换正文字体时，菜单和按钮", "也使用相同的字体。"],
    },
    OptionRow {
        column: Size,
        second: false,
        label: "界面字号跟随正文",
        hint: ["开启后随正文一起缩放。", "关闭后恢复独立设置的字号。"],
    },
    OptionRow {
        column: Size,
        second: true,
        label: "界面字号",
        hint: ["每次调整 5%。", "可选范围为 70%～150%。"],
    },
    OptionRow {
        column: Menu,
        second: false,
        label: "自动适应按钮宽度",
        hint: ["文字过长时自动缩小字号，", "使文字完整显示在按钮内。"],
    },
    OptionRow {
        column: Font,
        second: true,
        label: "中文缺字自动回退",
        hint: ["当前字体缺少汉字时，", "用备用字体补齐。"],
    },
    OptionRow {
        column: Menu,
        second: true,
        label: "保留原版艺术字",
        hint: ["保留标题菜单的英文艺术字", "和下方的中文小字。"],
    },
];
impl Layout {
    fn x(self, col: Column) -> i32 {
        match self {
            Self::Stars => match col {
                Font => 90,
                Size => 535,
                Preview => 980,
                Menu => 1425,
            },
            Self::Trilogy => match col {
                Font => 135,
                Menu => 575,
                Size => 1015,
                Preview => 1455,
            },
        }
    }
    fn width(self) -> i32 {
        if self == Self::Stars {
            380
        } else {
            420
        }
    }
    fn y(self, group: i32) -> i32 {
        match self {
            Self::Stars => 150 + 240 * group,
            Self::Trilogy => 130 + 270 * group,
        }
    }
    fn button(self, col: Column, group: i32, right: bool) -> Rect {
        let w = self.button_width();
        Rect(
            self.x(col) + if right { self.width() - w } else { 0 },
            self.y(group) + if self == Self::Stars { 25 } else { 20 },
            w,
            self.button_height(),
        )
    }
    fn button_width(self) -> i32 {
        if self == Self::Stars {
            185
        } else {
            200
        }
    }
    fn button_height(self) -> i32 {
        if self == Self::Stars {
            30
        } else {
            40
        }
    }
    fn choice(self, row: usize, right: bool) -> Rect {
        let spec = &ROWS[row];
        let mut r = self.button(spec.column, spec.second as i32, right);
        if row == 2 {
            r.2 = if self == Self::Stars { 86 } else { 90 };
            if right {
                r.0 = self.x(Size) + self.width() - r.2;
            }
        }
        r
    }
    fn back(self) -> Rect {
        Rect(
            self.x(Menu).max(self.x(Preview)) + self.width() - self.button_width(),
            973,
            self.button_width(),
            self.button_height(),
        )
    }
    fn dialog_duration(self) -> u64 {
        match self {
            Self::Stars => 120,
            Self::Trilogy => 130,
        }
    }

    fn answer(self, yes: bool) -> Rect {
        let dx = if self == Self::Stars { 110 } else { 140 };
        let w = self.button_width();
        let h = self.button_height();
        Rect(960 + if yes { -dx } else { dx } - w / 2, 554 - h / 2, w, h)
    }
    fn reset(self) -> Rect {
        match self {
            Self::Stars => Rect(1730, 80, 120, 30),
            Self::Trilogy => Rect(970, 20, 250, 30),
        }
    }
    fn preview(self) -> Rect {
        Rect(
            self.x(Preview),
            if self == Self::Stars { 765 } else { 820 },
            self.width(),
            80,
        )
    }
}
// The script still owns Reset at the original third slot. Swapping the
// two equal rectangles is its own inverse for script-initiated cursor moves.
fn swap_trilogy_x(x: i32, y: i32) -> i32 {
    let tab = Layout::Trilogy.tabs()[2];
    let reset = Layout::Trilogy.reset();
    if tab.has((x, y)) {
        reset.0 + (x - tab.0)
    } else if reset.has((x, y)) {
        tab.0 + (x - reset.0)
    } else {
        x
    }
}

const HELP: [&str; 6] = [
    "关闭后，界面使用默认中文字体，正文仍使用游戏中选择的字体。",
    "开启后，调整正文字号时，界面字号会一起变化。",
    "使用减号和加号调整界面字号。若无法调节，请先关闭「界面字号跟随正文」。",
    "开启后，较长的按钮文字会自动缩小。可在「效果预览」中查看。",
    "建议开启。当前字体缺字时，游戏会尝试从其他字体中选取对应的汉字。",
    "关闭后，标题菜单的英文艺术字将改为中文。可在下方查看效果。",
];
const HELP_KEYS: [&str; 6] = [
    "follow_font",
    "follow_size",
    "size",
    "fit",
    "fallback",
    "art",
];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Tab,
    Native,
    Sample(i32, bool),
    Back,
    Reset,
    Answer(bool),
    Choose(usize, bool),
}
fn hit(layout: Layout, open: bool, point: (i32, i32)) -> Option<Action> {
    let [general, voice, tab] = layout.tabs();
    if tab.has(point) {
        return Some(Action::Tab);
    }
    if !open {
        return None;
    }
    if layout.reset().has(point) {
        return Some(Action::Reset);
    }
    if general.has(point)
        || voice.has(point)
        || (point.1 >= 20
            && point.1 < 50
            && point.0 >= if layout == Layout::Stars { 1480 } else { 1300 })
    {
        return Some(Action::Native);
    }
    if layout.back().has(point) {
        return Some(Action::Back);
    }
    for group in 0..2 {
        for right in [false, true] {
            if layout.button(Preview, group, right).has(point) {
                return Some(Action::Sample(group, right));
            }
        }
    }
    for row in 0..ROWS.len() {
        for second in [false, true] {
            if layout.choice(row, second).has(point) {
                return Some(Action::Choose(row, second));
            }
        }
    }
    None
}
fn change(mut s: Settings, a: Action) -> Settings {
    match a {
        Action::Choose(0, b) => s.follow_font = !b,
        Action::Choose(1, b) => s.follow_size = !b,
        Action::Choose(2, b) if !s.follow_size => {
            s.percent = if b {
                (s.percent + 5).min(150)
            } else {
                (s.percent - 5).max(70)
            }
        }
        Action::Choose(3, b) => s.fit = !b,
        Action::Choose(4, b) => s.fallback = !b,
        Action::Choose(5, b) => s.keep_art = !b,
        Action::Answer(true) => return Settings::default(),
        _ => (),
    }
    s
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cue {
    Click,
    Confirm,
    Cancel,
}

impl Cue {
    fn path(self) -> &'static str {
        match self {
            Self::Click => "se_sys/003",
            Self::Confirm => "se_sys/002",
            Self::Cancel => "se_sys/005",
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum Exit {
    #[default]
    Idle,
    Requested,
    Script,
}

#[derive(Default)]
struct ResetDialog {
    pending: bool,
    elapsed_ms: u64,
}

impl ResetDialog {
    fn advance(&mut self, layout: Layout, dt: u64) {
        self.elapsed_ms = if self.pending {
            self.elapsed_ms
                .saturating_add(dt)
                .min(layout.dialog_duration())
        } else {
            self.elapsed_ms.saturating_sub(dt)
        };
    }

    fn closing(&self) -> bool {
        !self.pending && self.elapsed_ms != 0
    }

    // Native menu_bg fades linearly and expands from 10% height.
    fn transform(&self, layout: Layout) -> (f32, f32, f32) {
        let alpha = self.elapsed_ms as f32 / layout.dialog_duration() as f32;
        let scale = 1. - 0.9 * (1. - alpha).powi(2);
        let pivot = if layout == Layout::Stars { 522. } else { 540. };
        (alpha, scale, pivot)
    }
}

#[derive(Default)]
pub(crate) struct Tab {
    layout: Option<Layout>,
    open: bool,
    modal: bool,
    exit: Exit,
    reset: ResetDialog,
    cue: Option<Cue>,
    cursor: Option<(i32, i32)>,
    pressed: Option<MouseButton>,
    escape: bool,
    save_error: bool,
    atlas: Option<Atlas>,
    dirty: bool,
    controls: Option<skin::Controls>,
    unavailable: bool,
    title: Option<Vec<u8>>,
    pub(super) backdrop: Option<GpuTexture>,
    question: Option<Question>,
}
impl Tab {
    pub(super) fn texture(&self) -> &GpuTexture {
        &self.atlas.as_ref().unwrap().texture
    }

    pub(super) fn question_texture(&self) -> &GpuTexture {
        &self.question.as_ref().unwrap().texture
    }

    pub(crate) fn cursor_x_map(&self) -> Option<fn(i32, i32) -> i32> {
        if self.layout == Some(Layout::Trilogy)
            && self.atlas.is_some()
            && !self.unavailable
            && !self.modal
        {
            Some(swap_trilogy_x)
        } else {
            None
        }
    }

    pub(crate) fn advance(&mut self, dt: u64) {
        if let Some(layout) = self.layout {
            self.reset.advance(layout, dt);
        }
    }

    pub(crate) fn pauses_vm(&self) -> bool {
        self.open && self.exit == Exit::Idle
    }

    pub(crate) fn request_exit(&mut self) {
        if self.open && self.exit == Exit::Idle {
            self.exit = Exit::Requested;
            self.reset = ResetDialog::default();
            self.cursor = None;
        }
    }

    // Both answers hide menu_bg. Only cancellation releases ExitMode(3)
    // via ExitMode(4). On "yes" the VM still has shutdown work to do.
    fn sync_exit(&mut self, locked: bool) {
        self.exit = match (self.exit, locked) {
            // The request is consumed a few ticks before the script locks.
            (Exit::Requested, true) => Exit::Script,
            (Exit::Script, false) => Exit::Idle,
            (state, _) => state,
        };
    }

    // Script dialogs own input. Keep the interface page underneath a
    // native OS-close confirmation that was opened from this tab.
    fn set_modal(&mut self, active: bool) {
        self.modal = active;
        if active {
            self.open &= self.exit != Exit::Idle;
            self.reset = ResetDialog::default();
            self.cursor = None;
            self.escape = false;
        }
    }

    pub(crate) fn language_changed(&mut self, game: &mut crate::subsystem::world::GameData) {
        self.open = false;
        self.modal = false;
        self.exit = Exit::Idle;
        self.reset = ResetDialog::default();
        self.cue = None;
        self.layout = None;
        self.controls = None;
        self.unavailable = false;
        self.backdrop = None;
        self.title = None;
        self.atlas = None;
        self.dirty = false;
        prefs::sync(game);
        crate::subsystem::resources::texture::steam_ui::refresh(game);
    }

    pub(crate) fn sync(
        &mut self,
        game: &mut crate::subsystem::world::GameData,
        res: &GpuCommonResources,
    ) {
        self.sync_exit(game.get_lock_scripter());
        if let Some(cue) = self.cue.take() {
            if let Err(e) = game.se_player.play_system_cue(cue.path(), &game.vfs) {
                log::warn!("Could not play interface cue: {e}");
            }
        }
        if let Some(layout) = self.layout {
            if self.controls.is_none() && !self.unavailable {
                self.controls = skin::Controls::load(game, layout);
                if self.controls.is_none() {
                    self.unavailable = true;
                    log::warn!("Unsupported option controls, keeping the native page");
                    self.open = false;
                }
            }
        }
        // Size clicks only change the independent text atlas. Coalesce the
        // (much larger) native texture reload until the user leaves this page.
        self.dirty |= prefs::sync(game);
        if !self.open {
            if self.dirty && prefs::enabled() {
                crate::subsystem::resources::texture::steam_ui::refresh(game)
            }
            self.dirty = false;
        } else if self.backdrop.is_none() {
            let Some(layout) = self.layout else {
                self.open = false;
                return;
            };
            self.backdrop = self
                .controls
                .as_ref()
                .and_then(|c| skin::backdrop(game, res, layout, c));
            if self.backdrop.is_none() {
                log::warn!("Unsupported option sheets, keeping the native page");
                self.open = false;
                return;
            }
            self.title = skin::title(game, layout);
        }
    }

    fn hovered(&self) -> Option<Action> {
        let layout = self.layout?;
        let point = self.cursor?;
        if self.reset.closing() {
            return None;
        }
        if self.reset.pending {
            return [true, false]
                .into_iter()
                .find(|&yes| layout.answer(yes).has(point))
                .map(Action::Answer);
        }
        hit(layout, self.open, point)
    }

    fn answer_reset(&mut self, yes: bool) {
        self.reset.pending = false;
        self.cue = Some(if yes { Cue::Confirm } else { Cue::Cancel });
        if yes {
            self.save_error = !prefs::apply(change(prefs::desired(), Action::Answer(true)));
        }
    }
    fn handle_key(&mut self, key: &Key, pressed: bool, repeat: bool) -> bool {
        // The script polls Ctrl throughout the farewell, after menu_bg is gone.
        // Forward both edges even across page changes so a held key cannot stick.
        if self.modal || matches!(key, Key::Named(NamedKey::Control)) {
            return false;
        }
        let escape = matches!(key, Key::Named(NamedKey::Escape));
        if self.exit != Exit::Idle || self.reset.closing() {
            if escape && !pressed {
                self.escape = false;
            }
            return true;
        }
        if escape && (self.open || self.escape) {
            self.escape = pressed;
            if pressed && !repeat {
                if self.reset.pending {
                    self.answer_reset(false);
                } else {
                    self.open = false;
                    self.cue = Some(Cue::Cancel);
                }
            }
            return true;
        }
        if self.reset.pending && matches!(key, Key::Named(NamedKey::Enter)) && pressed && !repeat {
            self.answer_reset(true);
            return true;
        }
        self.open && self.layout.is_some() && !self.unavailable
    }

    pub(crate) fn handle_input(
        &mut self,
        event: &WindowEvent,
        cursor: (i32, i32),
        inside: bool,
    ) -> bool {
        if let WindowEvent::Focused(false) = event {
            self.pressed = None;
            self.cursor = None;
            self.escape = false;
            return false;
        }
        if let WindowEvent::MouseInput { state, button, .. } = event {
            if !state.is_pressed() && self.pressed == Some(*button) {
                self.pressed = None;
                return true;
            }
        }
        if let WindowEvent::KeyboardInput { event, .. } = event {
            return self.handle_key(&event.logical_key, event.state.is_pressed(), event.repeat);
        }
        if self.modal {
            return false;
        }
        if self.exit != Exit::Idle || self.reset.closing() {
            return matches!(
                event,
                WindowEvent::MouseInput { .. } | WindowEvent::MouseWheel { .. }
            );
        }
        if self.layout.is_none() || self.unavailable {
            return false;
        }
        self.cursor = inside.then_some(cursor);
        match event {
            WindowEvent::CursorLeft { .. } => {
                self.cursor = None;
                false
            }
            WindowEvent::MouseInput { state, button, .. } if state.is_pressed() => {
                let a = self.hovered();
                if *button == MouseButton::Left && a == Some(Action::Native) {
                    // The original script owns switching between its two tabs.
                    self.open = false;
                    return false;
                }
                if !self.open && !(*button == MouseButton::Left && a == Some(Action::Tab)) {
                    return false;
                }
                self.pressed = Some(*button);
                match (button, a) {
                    (MouseButton::Right, _) if self.reset.pending => self.answer_reset(false),
                    (MouseButton::Left, Some(Action::Answer(yes))) => self.answer_reset(yes),
                    (MouseButton::Right, _) | (MouseButton::Left, Some(Action::Back)) => {
                        self.open = false;
                        self.cue = Some(Cue::Cancel);
                    }
                    (MouseButton::Left, Some(Action::Tab)) if !self.open => {
                        self.open = true;
                        self.cue = Some(Cue::Click);
                    }
                    (MouseButton::Left, Some(Action::Reset)) => {
                        self.reset.pending = true;
                        self.cue = Some(Cue::Click);
                    }
                    (MouseButton::Left, Some(Action::Sample(..))) => self.cue = Some(Cue::Click),
                    (MouseButton::Left, Some(action @ Action::Choose(..))) => {
                        let old = prefs::desired();
                        let new = change(old, action);
                        if old != new || self.save_error {
                            self.cue = Some(Cue::Click);
                            self.save_error = !prefs::apply(new)
                        }
                    }
                    _ => (),
                }
                true
            }
            WindowEvent::MouseWheel { .. } => self.open,
            _ => false,
        }
    }
}

const WHITE: Vec4 = Vec4::ONE;
fn selected_ink() -> Vec4 {
    match std::env::var("FAVORITE_HD_UI_CN").as_deref() {
        Ok("irohika") => vec4(0.001, 0.078, 0.069, 1.),
        Ok("akaseka") => vec4(0.283, 0.025, 0.084, 1.),
        _ => vec4(0.007, 0.041, 0.086, 1.),
    }
}
struct OptionsPage {
    layout: Layout,
    sheet: u16,
    parts: u16,
    anchors: [usize; 2],
    reset_draw: Option<usize>,
    modal: Option<usize>,
    exit_layer: Option<usize>,
}

fn confirmation_sprite(name: &str) -> bool {
    name.eq_ignore_ascii_case("menu_bg")
        || (name
            .get(..5)
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case("menu_"))
            && name
                .get(name.len().saturating_sub(4)..)
                .is_some_and(|end| end.eq_ignore_ascii_case("_mes")))
}

impl GpuPrimRenderer {
    // Recognize the visible pair of native tabs, not just loaded resources.
    // This also excludes the unrelated 1920x1080 file/album and title screens.
    fn options_page(&self, motion: &MotionManager) -> Option<OptionsPage> {
        if self.virtual_size != (1920, 1080) || !prefs::enabled() {
            return None;
        }
        let graphs = motion.graphs();
        let mut sheet = None;
        let mut controls = None;
        let mut anchors = [usize::MAX; 2];
        let mut modal = None;
        let mut reset_draw = None;
        let mut exit_layer = None;
        for (i, draw) in self.draws.iter().enumerate() {
            // The script removes menu_bg before fading to black. Keep the
            // interface under the fade even while the page remains visible.
            if sheet.is_some()
                && self.ui_tab.exit != Exit::Idle
                && matches!(draw.tex, DrawTextureKey::White)
                && !draw.additive
            {
                let start = draw.vertex_range.start as usize;
                let a = self.vertices[start + 1].position;
                let b = self.vertices[start + 2].position;
                if a.x <= 0. && a.y <= 0. && b.x >= 1920. && b.y >= 1080. {
                    exit_layer.get_or_insert(i);
                }
            }
            let DrawTextureKey::Graph(id) = draw.tex else {
                continue;
            };
            let g = &graphs[id as usize];
            if !matches!(g.get_width(), 1500 | 1740 | 1920) && sheet.is_none() {
                continue;
            }
            let name = g.get_texture_path().rsplit(['/', '\\']).next()?;
            let start = draw.vertex_range.start as usize;
            let a = self.vertices[start + 1];
            let b = self.vertices[start + 2];
            if name.eq_ignore_ascii_case("opt_sheet1") || name.eq_ignore_ascii_case("opt_sheet2") {
                if a.color.w < 0.95 || (g.get_width(), g.get_height()) != (1920, 1080) {
                    return None;
                }
                sheet = Some(id);
                modal = None;
                exit_layer = None;
                reset_draw = None;
                controls = None;
                anchors = [usize::MAX; 2];
            } else if sheet.is_some() {
                if self.ui_tab.exit != Exit::Idle && name.eq_ignore_ascii_case("menu_byebye") {
                    exit_layer.get_or_insert(i);
                    continue;
                }
                if confirmation_sprite(name) {
                    modal.get_or_insert(i);
                    continue;
                }
                if name.eq_ignore_ascii_case("slf_load_bg")
                    || name.eq_ignore_ascii_case("slf_save_bg")
                {
                    return None;
                }
                if !name.eq_ignore_ascii_case("opt_parts") || a.color.w < 0.95 {
                    continue;
                }
                let Some(layout) = Layout::identify(g.get_width(), g.get_height()) else {
                    continue;
                };
                let rect = Rect(
                    a.position.x.round() as i32,
                    a.position.y.round() as i32,
                    (b.position.x - a.position.x).round() as i32,
                    (b.position.y - a.position.y).round() as i32,
                );
                if a.texture_coordinate.y > 0.001 {
                    if layout == Layout::Trilogy
                        && rect == layout.tabs()[2]
                        && (a.texture_coordinate.y * g.get_height() as f32).round() == 30.
                    {
                        reset_draw = Some(i);
                    }
                    continue;
                }
                for (n, tab) in layout.tabs()[..2].iter().enumerate() {
                    if rect == *tab {
                        anchors[n] = i;
                        controls = Some((layout, id))
                    }
                }
            }
        }
        let (layout, parts) = controls?;
        if anchors.contains(&usize::MAX) || (layout == Layout::Trilogy && reset_draw.is_none()) {
            return None;
        }
        Some(OptionsPage {
            layout,
            sheet: sheet?,
            parts,
            anchors,
            reset_draw,
            modal,
            exit_layer,
        })
    }
    pub(super) fn interface_layer(&mut self, res: &GpuCommonResources, motion: &MotionManager) {
        // Inspect original sprite names before the Stars renderer replaces
        // the question with its independent high-resolution text layer.
        let page = self.options_page(motion);
        self.confirmation_layer(res, motion);
        self.ui_tab
            .set_modal(page.as_ref().is_some_and(|p| p.modal.is_some()));
        let Some(OptionsPage {
            layout,
            sheet,
            parts,
            anchors,
            reset_draw,
            modal,
            exit_layer,
        }) = page
        else {
            self.ui_tab.open = false;
            self.ui_tab.exit = Exit::Idle;
            self.ui_tab.reset = ResetDialog::default();
            self.ui_tab.layout = None;
            self.ui_tab.controls = None;
            self.ui_tab.unavailable = false;
            self.ui_tab.atlas = None;
            self.ui_tab.title = None;
            self.ui_tab.backdrop = None;
            return;
        };
        if self.ui_tab.layout != Some(layout) {
            self.ui_tab.layout = Some(layout);
            self.ui_tab.controls = None;
            self.ui_tab.unavailable = false;
            self.ui_tab.atlas = None;
            self.ui_tab.backdrop = None;
        }
        if self.ui_tab.unavailable {
            return;
        }
        let Some(controls) = &self.ui_tab.controls else {
            return;
        };
        let style = prefs::style();
        let open = self.ui_tab.open && self.ui_tab.backdrop.is_some();
        if !self
            .ui_tab
            .atlas
            .as_ref()
            .is_some_and(|a| a.epoch == style.epoch && (!open || a.full))
        {
            self.ui_tab.atlas = Atlas::build(
                res,
                &style,
                open,
                layout,
                self.ui_tab.title.as_deref(),
                controls,
            );
        }
        if self.ui_tab.atlas.is_none() {
            log::warn!("Unable to compose interface tab, keeping the native page");
            self.ui_tab.open = false;
            self.ui_tab.unavailable = true;
            return;
        }
        let before = self.draws.len();
        let [general, voice, tab] = layout.tabs();
        if open {
            // De-select both original tabs without modifying the VM's sprite
            // rectangles. Their original state is rebuilt next frame.
            let (tw, th) = self.ui_tab.texture().size();
            let dims = vec2(tw as f32, th as f32);
            for (draw, rect, base) in [(anchors[0], general, 0), (anchors[1], voice, 3 * general.2)]
            {
                let hot =
                    !self.ui_tab.reset.pending && self.ui_tab.cursor.is_some_and(|p| rect.has(p));
                let range = self.draws[draw].vertex_range.clone();
                let vertices = &mut self.vertices[range.start as usize..range.end as usize];
                let u = base + if hot { rect.2 } else { 0 };
                self.draws[draw].tex = DrawTextureKey::Interface;
                for v in vertices {
                    v.texture_coordinate = vec2(
                        v.position.x - rect.0 as f32 + u as f32,
                        v.position.y - rect.1 as f32 + Atlas::NATIVE_Y as f32,
                    ) / dims;
                }
            }
        }
        if let Some(draw) = reset_draw {
            // Shift only the native Reset quad. Keep its animation, mask and
            // script state, including the highlighted frame behind a dialog.
            let range = self.draws[draw].vertex_range.clone();
            let vertices = &mut self.vertices[range.start as usize..range.end as usize];
            let reset = layout.reset();
            let du = if open {
                let frame = if self.ui_tab.hovered() == Some(Action::Reset) {
                    reset.2
                } else {
                    0
                };
                frame as f32 / motion.graphs()[parts as usize].get_width() as f32
                    - vertices[1].texture_coordinate.x
            } else {
                0.
            };
            for v in vertices {
                v.position.x += (reset.0 - tab.0) as f32;
                v.texture_coordinate.x += du;
            }
        }
        let hover = self.ui_tab.hovered();
        if layout == Layout::Stars {
            // Continue the original button gap through the glowing header line.
            self.native_piece(
                sheet,
                Rect(tab.0 - 4, 28, tab.2 + 8, 14),
                Rect(tab.0 - 4, 25, tab.2 + 8, 2),
            );
        }
        let frame = if open {
            2
        } else if hover == Some(Action::Tab) {
            1
        } else {
            0
        };
        let x = frame * tab.2;
        // The first row holds the three full-resolution native tab frames.
        let (tw, th) = self.ui_tab.texture().size();
        let dims = vec2(tw as f32, th as f32);
        self.emit_sprite_vertices(
            Mat4::from_translation(vec3(tab.0 as f32, tab.1 as f32, 0.)),
            tab.2 as f32,
            tab.3 as f32,
            vec2(x as f32, 0.) / dims,
            vec2((x + tab.2) as f32, tab.3 as f32) / dims,
            WHITE,
            DrawTextureKey::Interface,
            false,
        );
        if open {
            self.draw_interface(layout, sheet, parts, &style, hover);
            if self.ui_tab.reset.elapsed_ms > 0 {
                self.draw_reset(layout, hover);
            }
            let insert = modal.unwrap_or(before).min(exit_layer.unwrap_or(before));
            let added = self.draws.len() - before;
            self.draws[insert..].rotate_right(added);
            if insert <= self.root0_draw_end {
                self.root0_draw_end += added;
            }
        } else {
            // Keep the new tab in the same draw tree as its neighbours,
            // below any subsequent dimmer, dialog and transition sprites.
            let insert = anchors[0].max(anchors[1]) + 1;
            let added = self.draws.len() - before;
            self.draws[insert..].rotate_right(added);
            if insert <= self.root0_draw_end {
                self.root0_draw_end += added;
            }
        }
    }
    fn native_piece(&mut self, id: u16, r: Rect, uv: Rect) {
        let (w, h) = self.graph_cache[&id].texture.size();
        let dims = vec2(w as f32, h as f32);
        self.emit_sprite_vertices(
            Mat4::from_translation(vec3(r.0 as f32, r.1 as f32, 0.)),
            r.2 as f32,
            r.3 as f32,
            vec2(uv.0 as f32, uv.1 as f32) / dims,
            vec2((uv.0 + uv.2) as f32, (uv.1 + uv.3) as f32) / dims,
            WHITE,
            DrawTextureKey::Graph(id),
            false,
        );
    }
    fn word(&mut self, id: &str, (x, y): (i32, i32), left: bool, color: Vec4) {
        let atlas = self.ui_tab.atlas.as_ref().unwrap();
        let Rect(u, v, w, h) = atlas.labels[id];
        let (tw, th) = atlas.texture.size();
        let dims = vec2(tw as f32, th as f32);
        let x = x as f32 - if left { 0. } else { w as f32 / 4. };
        self.emit_sprite_vertices(
            Mat4::from_translation(vec3(x, y as f32 - h as f32 / 4., 0.)),
            w as f32 / 2.,
            h as f32 / 2.,
            vec2(u as f32, v as f32) / dims,
            vec2((u + w) as f32, (v + h) as f32) / dims,
            color,
            DrawTextureKey::Interface,
            false,
        );
    }
    fn sheet_piece(&mut self, r: Rect, src: Rect, alpha: f32) {
        let dims = vec2(1920., 1080.);
        self.emit_sprite_vertices(
            Mat4::from_translation(vec3(r.0 as f32, r.1 as f32, 0.)),
            r.2 as f32,
            r.3 as f32,
            vec2(src.0 as f32, src.1 as f32) / dims,
            vec2((src.0 + src.2) as f32, (src.1 + src.3) as f32) / dims,
            vec4(1., 1., 1., alpha),
            DrawTextureKey::InterfaceBackdrop,
            false,
        );
    }
    fn native_button(&mut self, layout: Layout, r: Rect, label: &str, state: i32, disabled: bool) {
        let origin = if r.2 == layout.button_width() { 0 } else { 600 };
        self.sheet_piece(
            r,
            Rect(origin + r.2 * state, 0, r.2, r.3),
            if disabled { 0.43 } else { 1. },
        );
        let color = if disabled {
            vec4(1., 1., 1., 0.52)
        } else if state == 2 && layout == Layout::Trilogy {
            selected_ink()
        } else {
            WHITE
        };
        self.word(label, r.center(), false, color);
    }
    fn draw_reset(&mut self, layout: Layout, hover: Option<Action>) {
        let atlas = self.ui_tab.atlas.as_ref().unwrap();
        let (tw, th) = atlas.texture.size();
        let dims = vec2(tw as f32, th as f32);
        let pixel = vec2(2046.5, 1.5) / dims;
        let panel = atlas.labels.get("panel").copied();
        let (alpha, scale, pivot) = self.ui_tab.reset.transform(layout);
        self.emit_sprite_vertices(
            Mat4::IDENTITY,
            1920.,
            1080.,
            pixel,
            pixel,
            vec4(0., 0., 0., 0.32 * alpha),
            DrawTextureKey::Interface,
            false,
        );
        let first = self.vertices.len();
        let (w, h, uv0, uv1, tint) = if let Some(Rect(x, y, w, h)) = panel {
            (
                w,
                h,
                vec2(x as f32, y as f32) / dims,
                vec2((x + w) as f32, (y + h) as f32) / dims,
                WHITE,
            )
        } else {
            (550, 180, pixel, pixel, vec4(0.01, 0.09, 0.16, 0.95))
        };
        self.emit_sprite_vertices(
            Mat4::from_translation(vec3((960 - w / 2) as f32, (540 - h / 2) as f32, 0.)),
            w as f32,
            h as f32,
            uv0,
            uv1,
            tint,
            DrawTextureKey::Interface,
            false,
        );
        self.word("reset_question", (960, 488), false, WHITE);
        for (yes, label) in [(true, "是"), (false, "否")] {
            self.native_button(
                layout,
                layout.answer(yes),
                label,
                (hover == Some(Action::Answer(yes))) as i32,
                false,
            );
        }
        self.word(
            "reset_scope",
            (960, if layout == Layout::Stars { 613 } else { 617 }),
            false,
            WHITE,
        );
        // Animate frame, text and buttons together, leaving the dimmer full-screen.
        if alpha < 1. {
            for v in &mut self.vertices[first..] {
                v.position.y = pivot + (v.position.y - pivot) * scale;
                v.color.w *= alpha;
            }
        }
    }

    fn draw_interface(
        &mut self,
        layout: Layout,
        sheet: u16,
        parts: u16,
        style: &Style,
        hover: Option<Action>,
    ) {
        let s = style.settings;
        let stars = layout == Layout::Stars;
        // Keep the live navigation and leave the localized help badge in place.
        let body = Rect(0, 70, 1920, 1010);
        self.sheet_piece(body, body, 1.);
        let help_badge = if stars {
            Rect(67, 924, 80, 33)
        } else {
            Rect(122, 923, 82, 37)
        };
        self.native_piece(sheet, help_badge, help_badge);
        if stars {
            self.native_piece(
                parts,
                layout.reset(),
                Rect(
                    1140 + 120 * (hover == Some(Action::Reset)) as i32,
                    30,
                    120,
                    30,
                ),
            );
        }
        for col in COLUMNS {
            let x = layout.x(col);
            self.word(
                col.label(),
                if stars { (x - 10, 99) } else { (x + 24, 95) },
                true,
                WHITE,
            );
        }
        for (i, spec) in ROWS.iter().enumerate() {
            let x = layout.x(spec.column);
            let y = layout.y(spec.second as i32);
            self.word(spec.label, (x, y), true, WHITE);
            for (line, hint) in spec.hint.iter().enumerate() {
                self.word(hint, (x, y + 93 + line as i32 * 32), true, WHITE);
            }
            let value = [
                s.follow_font,
                s.follow_size,
                false,
                s.fit,
                s.fallback,
                s.keep_art,
            ][i];
            for right in [false, true] {
                let rect = layout.choice(i, right);
                let hot = hover == Some(Action::Choose(i, right));
                if i == 2 {
                    let disabled = s.follow_size
                        || if right {
                            s.percent >= 150
                        } else {
                            s.percent <= 70
                        };
                    self.native_button(
                        layout,
                        rect,
                        if right { "+" } else { "−" },
                        (hot && !disabled) as i32,
                        disabled,
                    );
                } else {
                    let state = if right != value { 2 } else { hot as i32 };
                    self.native_button(layout, rect, if right { "否" } else { "是" }, state, false);
                }
            }
        }
        let center = |col| layout.x(col) + layout.width() / 2;
        let label_y = layout.y(2);
        self.word(
            "percent",
            (center(Size), layout.choice(2, false).center().1),
            false,
            WHITE,
        );
        self.word("当前字体", (layout.x(Font), label_y), true, WHITE);
        let font_field = layout.y(2) + 40;
        let field = if stars {
            Rect(0, 558, 265, 30)
        } else {
            Rect(0, 728, 260, 40)
        };
        self.native_piece(
            parts,
            Rect(layout.x(Font), font_field - field.3 / 2, field.2, field.3),
            field,
        );
        self.word(
            "name",
            (layout.x(Font) + if stars { 10 } else { 22 }, font_field),
            true,
            WHITE,
        );
        self.word("font_hint", (layout.x(Font), label_y + 100), true, WHITE);
        self.word("字号预览", (layout.x(Size), label_y), true, WHITE);
        self.word("font_sample", (center(Size), label_y + 87), false, WHITE);
        self.word("标题预览", (layout.x(Menu), label_y), true, WHITE);
        self.word("sample_title", (center(Menu), label_y + 87), false, WHITE);
        let x = layout.x(Preview);
        for (group, title, labels) in [
            (0, "按钮文字", ["保存存档", "读取存档"]),
            (1, "长文字预览", ["返回上一个选项", "返回标题画面"]),
        ] {
            self.word(title, (x, layout.y(group)), true, WHITE);
            for right in [false, true] {
                let hot = hover == Some(Action::Sample(group, right));
                let state = if hot {
                    1
                } else if right == (group == 0) {
                    2
                } else {
                    0
                };
                self.native_button(
                    layout,
                    layout.button(Preview, group, right),
                    labels[right as usize],
                    state,
                    false,
                );
            }
        }
        self.word("文字预览", (x, label_y), true, WHITE);
        self.word("preview_hint", (x, label_y + 46), true, WHITE);
        let r = layout.preview();
        self.word("sample_1", (x + 10, r.1 + 21), true, WHITE);
        self.word("sample_2", (x + 10, r.1 + 58), true, WHITE);
        self.native_button(
            layout,
            layout.back(),
            "返回",
            (hover == Some(Action::Back)) as i32,
            false,
        );
        let (help, hint) = match hover {
            Some(Action::Choose(i, _)) => (ROWS[i].label, HELP_KEYS[i]),
            Some(Action::Sample(..)) => ("效果预览", "sample_hint"),
            Some(Action::Reset) => ("reset_hint", "back_hint"),
            Some(Action::Back) => ("back_hint", "help"),
            _ => ("help", "back_hint"),
        };
        let hx = if stars { 157 } else { 213 };
        if self.ui_tab.save_error {
            self.word("write_error", (hx, 947), true, WHITE);
            self.word("back_hint", (hx, 982), true, WHITE);
        } else {
            self.word(help, (hx, 947), true, WHITE);
            self.word(hint, (hx, 982), true, WHITE);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn confirmations_keep_the_header_but_own_the_input() {
        use winit::event::{DeviceId, ElementState};
        for id in [
            "menu_bg",
            "menu_init_mes",
            "MENU_EXIT_MES",
            "menu_title_mes",
        ] {
            assert!(confirmation_sprite(id));
        }
        for id in ["slf_load_bg", "slf_save_bg", "opt_parts", "opt_sheet2"] {
            assert!(!confirmation_sprite(id));
        }
        for layout in [Layout::Stars, Layout::Trilogy] {
            let point = layout.tabs()[2].center();
            let mut tab = Tab {
                layout: Some(layout),
                cursor: Some(point),
                ..Default::default()
            };
            assert_eq!(tab.hovered(), Some(Action::Tab));
            let click = |state| WindowEvent::MouseInput {
                device_id: DeviceId::dummy(),
                state,
                button: MouseButton::Left,
            };
            tab.set_modal(true);
            assert_eq!(tab.layout, Some(layout));
            assert_eq!(tab.hovered(), None);
            for state in [ElementState::Pressed, ElementState::Released] {
                assert!(!tab.handle_input(&click(state), point, true));
                assert!(!tab.pauses_vm());
            }
            tab.set_modal(false);
            assert!(tab.handle_input(&click(ElementState::Pressed), point, true));
            assert!(tab.pauses_vm());
        }
    }

    #[test]
    fn anchors_preserve_reset_and_native_pages() {
        for page in [Layout::Stars, Layout::Trilogy] {
            let [a, b, c] = page.tabs();
            assert_eq!(hit(page, false, c.center()), Some(Action::Tab));
            for n in [a, b] {
                assert_eq!(hit(page, false, n.center()), None);
                assert_eq!(hit(page, true, n.center()), Some(Action::Native));
            }
            assert_eq!(hit(page, false, (c.0 + c.2, c.1)), None);
            for row in 0..6 {
                for second in [true, false] {
                    let at = page.choice(row, second).center();
                    assert_eq!(hit(page, true, at), Some(Action::Choose(row, second)));
                    assert_eq!(hit(page, false, at), None);
                }
            }
        }
        assert_eq!(hit(Layout::Trilogy, false, (954, 35)), Some(Action::Tab));
        assert_eq!(hit(Layout::Trilogy, false, (1095, 35)), None);
        assert_eq!(hit(Layout::Trilogy, true, (1095, 35)), Some(Action::Reset));
        assert_eq!(Layout::identify(1500, 884), None);
    }
    #[test]
    fn trilogy_header_swaps_only_the_two_button_rectangles() {
        let layout = Layout::Trilogy;
        assert_eq!(layout.tabs()[2].center(), (835, 35));
        assert_eq!(layout.reset().center(), (1095, 35));
        for y in [20, 35, 49] {
            for x in 710..960 {
                assert_eq!(swap_trilogy_x(x, y), x + 260);
                assert_eq!(swap_trilogy_x(x + 260, y), x);
            }
        }
        for (x, y) in [
            (709, 35),
            (960, 35),
            (969, 35),
            (1220, 35),
            (835, 19),
            (1095, 50),
        ] {
            assert_eq!(swap_trilogy_x(x, y), x);
        }
        assert_eq!(Layout::Stars.tabs()[2], Rect(920, 20, 135, 30));
        assert_eq!(Layout::Stars.reset(), Rect(1730, 80, 120, 30));
    }

    #[test]
    fn controls_follow_the_native_grid_and_previews_do_not_change_settings() {
        for layout in [Layout::Stars, Layout::Trilogy] {
            assert_eq!(
                hit(layout, true, layout.reset().center()),
                Some(Action::Reset)
            );
            assert_eq!(
                hit(layout, true, layout.back().center()),
                Some(Action::Back)
            );
            assert_eq!(hit(layout, false, layout.reset().center()), None);
            assert_eq!(hit(layout, false, layout.back().center()), None);
            let mut xs = COLUMNS.map(|col| layout.x(col));
            xs.sort();
            assert_eq!(
                xs,
                if layout == Layout::Stars {
                    [90, 535, 980, 1425]
                } else {
                    [135, 575, 1015, 1455]
                }
            );
            for right in [false, true] {
                for row in 0..ROWS.len() {
                    let r = layout.choice(row, right);
                    let x = layout.x(ROWS[row].column);
                    assert!(r.0 >= x && r.0 + r.2 <= x + layout.width());
                    for point in [(r.0, r.1), (r.0 + r.2 - 1, r.1 + r.3 - 1)] {
                        assert_eq!(hit(layout, true, point), Some(Action::Choose(row, right)));
                    }
                }
                for group in [0, 1] {
                    let p = layout.button(Preview, group, right).center();
                    let sample = hit(layout, true, p).unwrap();
                    assert_eq!(sample, Action::Sample(group, right));
                    assert_eq!(hit(layout, false, p), None);
                    let s = Settings {
                        percent: 125,
                        follow_font: false,
                        ..Settings::default()
                    };
                    assert_eq!(change(s, sample), s);
                }
            }
        }
    }

    #[test]
    fn follow_retains_manual_value_and_clamps() {
        let mut s = Settings::default();
        for _ in 0..20 {
            s = change(s, Action::Choose(2, false))
        }
        assert_eq!(s.percent, 70);
        s = change(s, Action::Choose(1, false));
        assert_eq!(s.scale(145), 145);
        assert_eq!(change(s, Action::Choose(2, true)), s);
        s = change(s, Action::Choose(1, true));
        assert_eq!(s.scale(145), 70);
        for _ in 0..20 {
            s = change(s, Action::Choose(2, true))
        }
        assert_eq!(s.percent, 150);
        assert_eq!(change(s, Action::Reset), s);
        assert_eq!(change(s, Action::Answer(false)), s);
        assert_eq!(change(s, Action::Answer(true)), Settings::default());
    }
    #[test]
    fn reset_follows_native_time_and_can_reverse_during_opening() {
        for (layout, duration, pivot) in [(Layout::Stars, 120, 522.), (Layout::Trilogy, 130, 540.)]
        {
            let mut tab = Tab {
                layout: Some(layout),
                open: true,
                ..Default::default()
            };
            tab.reset.pending = true;
            tab.advance(duration / 2);
            let (alpha, scale, y) = tab.reset.transform(layout);
            assert_eq!((alpha, y), (0.5, pivot));
            assert!((scale - 0.775).abs() < 0.0001);
            tab.answer_reset(false);
            tab.advance(10);
            assert!(tab.reset.closing() && tab.reset.transform(layout).0 < alpha);
            tab.advance(duration);
            assert_eq!(tab.reset.elapsed_ms, 0);
            tab.reset.pending = true;
            tab.advance(u64::MAX);
            assert_eq!(tab.reset.transform(layout), (1., 1., pivot));
        }
    }

    #[test]
    fn reset_blocks_other_controls_and_cancel_keeps_page_open() {
        use winit::event::{DeviceId, ElementState};
        for layout in [Layout::Stars, Layout::Trilogy] {
            let mut tab = Tab {
                layout: Some(layout),
                ..Default::default()
            };
            let click = |tab: &mut Tab, button, rect: Rect| {
                for state in [ElementState::Pressed, ElementState::Released] {
                    let event = WindowEvent::MouseInput {
                        device_id: DeviceId::dummy(),
                        state,
                        button,
                    };
                    assert!(tab.handle_input(&event, rect.center(), true));
                }
                tab.cue.take()
            };
            let [general, _, interface] = layout.tabs();
            let left = MouseButton::Left;
            assert_eq!(click(&mut tab, left, interface), Some(Cue::Click));
            for cancel in [left, MouseButton::Right] {
                assert_eq!(click(&mut tab, left, layout.reset()), Some(Cue::Click));
                tab.advance(layout.dialog_duration());
                for blocked in [general, layout.choice(0, false), layout.back()] {
                    assert_eq!(click(&mut tab, left, blocked), None);
                    assert!(tab.reset.pending && tab.pauses_vm());
                }
                tab.cursor = Some(layout.answer(true).center());
                assert_eq!(tab.hovered(), Some(Action::Answer(true)));
                assert_eq!(
                    click(&mut tab, cancel, layout.answer(false)),
                    Some(Cue::Cancel)
                );
                assert!(!tab.reset.pending && tab.pauses_vm());
                tab.advance(16);
                assert!(tab.reset.closing());
                assert_eq!(click(&mut tab, left, general), None);
                assert_eq!(click(&mut tab, MouseButton::Right, general), None);
                assert!(tab.pauses_vm());
                tab.advance(layout.dialog_duration());
                assert!(!tab.reset.closing());
            }
            assert_eq!(click(&mut tab, left, layout.back()), Some(Cue::Cancel));
            assert!(!tab.pauses_vm());
        }
    }

    #[test]
    fn ctrl_reaches_the_script_before_during_and_after_exit_confirmation() {
        let ctrl = Key::Named(NamedKey::Control);
        let enter = Key::Named(NamedKey::Enter);
        for layout in [Layout::Stars, Layout::Trilogy] {
            let mut tab = Tab {
                open: true,
                layout: Some(layout),
                ..Default::default()
            };
            assert!(!tab.handle_key(&ctrl, true, false));
            tab.request_exit();
            assert!(!tab.handle_key(&ctrl, false, false));
            tab.sync_exit(true);
            tab.set_modal(true);
            assert!(!tab.handle_key(&ctrl, true, false));
            assert!(!tab.handle_key(&enter, true, false));
            tab.set_modal(false);
            assert!(!tab.handle_key(&ctrl, false, false));
            assert!(!tab.handle_key(&ctrl, true, false));
            assert!(!tab.handle_key(&ctrl, true, true));
            assert!(tab.handle_key(&enter, true, false));
            assert!(!tab.pauses_vm());
            tab.sync_exit(false);
            assert!(!tab.handle_key(&ctrl, false, false));
            assert!(tab.pauses_vm());
        }
    }

    #[test]
    fn exit_preempts_reset_and_lends_the_vm_to_the_native_dialog() {
        for layout in [Layout::Stars, Layout::Trilogy] {
            let mut tab = Tab {
                layout: Some(layout),
                open: true,
                reset: ResetDialog {
                    pending: true,
                    elapsed_ms: 60,
                },
                ..Default::default()
            };
            assert!(tab.pauses_vm());
            tab.request_exit();
            assert!(!tab.reset.pending && !tab.pauses_vm());
            assert_eq!(tab.reset.elapsed_ms, 0);
            tab.sync_exit(false);
            tab.set_modal(false);
            assert!(!tab.pauses_vm());
            tab.sync_exit(true);
            tab.set_modal(true);
            assert!(tab.open && !tab.pauses_vm());
            tab.set_modal(false);
            assert!(!tab.pauses_vm());
            tab.sync_exit(false);
            assert!(tab.pauses_vm());
        }
    }

    #[test]
    fn consume_open_and_close_pairs_without_leaking_to_script() {
        use winit::event::{DeviceId, ElementState};
        let mut tab = Tab {
            layout: Some(Layout::Stars),
            ..Default::default()
        };
        let click = |tab: &mut Tab, button, pos| {
            for state in [ElementState::Pressed, ElementState::Released] {
                let event = WindowEvent::MouseInput {
                    device_id: DeviceId::dummy(),
                    state,
                    button,
                };
                assert!(tab.handle_input(&event, pos, true));
            }
        };
        click(
            &mut tab,
            MouseButton::Left,
            Layout::Stars.tabs()[2].center(),
        );
        assert!(tab.open);
        click(&mut tab, MouseButton::Right, (456, 567));
        assert!(!tab.open);
        assert!(tab.pressed.is_none());
    }
}
