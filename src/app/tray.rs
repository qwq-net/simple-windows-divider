//! タスクトレイ常駐の UI（アイコン＋右クリックメニュー）。
//!
//! 主要設定はメニュー内で直接変更できる。状態系はチェック式（[`CheckMenuItem`]）、分割数はサブメニューの
//! 選択式（現在値にチェック）。詳細（除外プロセスなど）は「設定ファイルを開く」で TOML を編集する。
//! 操作は [`tray_icon::menu::MenuEvent`] のグローバルチャネルへ届き、`app` が [`Tray::poll`] で取り込む。

use std::collections::HashMap;

use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem, Submenu};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

/// 列数・行数としてメニューに並べる選択肢。
const SPLIT_CHOICES: &[u32] = &[1, 2, 3, 4, 5, 6];

/// トレイのチェック表示へ反映する状態のスナップショット。生成時の初期表示と、変更後の同期に使う。
pub struct TrayView {
    pub enabled: bool,
    pub disable_snap: bool,
    pub auto_aspect: bool,
    pub autostart: bool,
    pub columns: u32,
    pub rows: u32,
}

/// トレイメニューから発生する操作。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TrayCommand {
    ToggleEnabled,
    ToggleDisableSnap,
    ToggleAutoAspect,
    SetColumns(u32),
    SetRows(u32),
    OpenSettings,
    ReloadConfig,
    ToggleAutostart,
    Quit,
}

/// トレイアイコン本体とメニュー項目を保持する。Drop でアイコンが消える。
pub struct Tray {
    _tray: TrayIcon,
    /// メニュー項目の id と、選択時に行う操作の対応。
    commands: HashMap<MenuId, TrayCommand>,
    enabled_item: CheckMenuItem,
    disable_snap_item: CheckMenuItem,
    auto_aspect_item: CheckMenuItem,
    autostart_item: CheckMenuItem,
    columns_items: Vec<(u32, CheckMenuItem)>,
    rows_items: Vec<(u32, CheckMenuItem)>,
}

impl Tray {
    /// トレイを生成する。`view` の状態（有効・スナップ無効・自動起動・列数・行数）を初期表示に反映する。
    pub fn new(view: &TrayView) -> Option<Tray> {
        let enabled_item = CheckMenuItem::new("ウィンドウ管理を有効化", true, view.enabled, None);
        let disable_snap_item = CheckMenuItem::new("標準スナップを無効化", true, view.disable_snap, None);
        let auto_aspect_item = CheckMenuItem::new("アスペクト比で自動分割", true, view.auto_aspect, None);
        let columns_menu = Submenu::new("列数（横の分割）", true);
        let columns_items = append_choices(&columns_menu, view.columns);
        let rows_menu = Submenu::new("行数（縦の分割）", true);
        let rows_items = append_choices(&rows_menu, view.rows);
        let open_item = MenuItem::new("設定ファイルを開く", true, None);
        let reload_item = MenuItem::new("設定を再読み込み", true, None);
        let autostart_item = CheckMenuItem::new("ログオン時に自動起動", true, view.autostart, None);
        let quit_item = MenuItem::new("終了", true, None);

        let menu = Menu::new();
        menu.append_items(&[
            &enabled_item,
            &disable_snap_item,
            &auto_aspect_item,
            &PredefinedMenuItem::separator(),
            &columns_menu,
            &rows_menu,
            &PredefinedMenuItem::separator(),
            &open_item,
            &reload_item,
            &autostart_item,
            &PredefinedMenuItem::separator(),
            &quit_item,
        ])
        .ok()?;

        let mut commands = HashMap::from([
            (enabled_item.id().clone(), TrayCommand::ToggleEnabled),
            (disable_snap_item.id().clone(), TrayCommand::ToggleDisableSnap),
            (auto_aspect_item.id().clone(), TrayCommand::ToggleAutoAspect),
            (open_item.id().clone(), TrayCommand::OpenSettings),
            (reload_item.id().clone(), TrayCommand::ReloadConfig),
            (autostart_item.id().clone(), TrayCommand::ToggleAutostart),
            (quit_item.id().clone(), TrayCommand::Quit),
        ]);
        commands.extend(columns_items.iter().map(|(v, it)| (it.id().clone(), TrayCommand::SetColumns(*v))));
        commands.extend(rows_items.iter().map(|(v, it)| (it.id().clone(), TrayCommand::SetRows(*v))));

        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("windows-divider")
            .with_icon(default_icon())
            .build()
            .ok()?;

        Some(Tray {
            _tray: tray,
            commands,
            enabled_item,
            disable_snap_item,
            auto_aspect_item,
            autostart_item,
            columns_items,
            rows_items,
        })
    }

    /// 保留中のメニューイベントを 1 件取り出してコマンド化する。無ければ `None`。
    pub fn poll(&self) -> Option<TrayCommand> {
        let ev = MenuEvent::receiver().try_recv().ok()?;
        self.commands.get(&ev.id).copied()
    }

    /// メニューのチェック表示を `view` の状態へ一括で合わせる。設定の直接編集やメニュー操作後の同期に使う。
    pub fn apply(&self, view: &TrayView) {
        self.enabled_item.set_checked(view.enabled);
        self.disable_snap_item.set_checked(view.disable_snap);
        self.auto_aspect_item.set_checked(view.auto_aspect);
        self.autostart_item.set_checked(view.autostart);
        check_only(&self.columns_items, view.columns);
        check_only(&self.rows_items, view.rows);
    }
}

/// サブメニューに 1..=6 のチェック項目を追加し、`current` にだけチェックを付ける。`(値, 項目)` を返す。
fn append_choices(submenu: &Submenu, current: u32) -> Vec<(u32, CheckMenuItem)> {
    let mut items = Vec::new();
    for &v in SPLIT_CHOICES {
        let item = CheckMenuItem::new(v.to_string(), true, v == current, None);
        let _ = submenu.append(&item);
        items.push((v, item));
    }
    items
}

/// `value` の項目だけチェックし、他は外す（ラジオボタン的な相互排他）。
fn check_only(items: &[(u32, CheckMenuItem)], value: u32) {
    for (v, item) in items {
        item.set_checked(*v == value);
    }
}

/// 32x32 の簡易アイコン（左右 2 分割を表す。左=青系・右=灰系・枠線あり）。
fn default_icon() -> Icon {
    const S: u32 = 32;
    let mut rgba = Vec::with_capacity((S * S * 4) as usize);
    for y in 0..S {
        for x in 0..S {
            let border = x == 0 || y == 0 || x == S - 1 || y == S - 1 || x == S / 2;
            let (r, g, b) = if border {
                (40, 40, 40)
            } else if x < S / 2 {
                (70, 130, 200)
            } else {
                (200, 200, 205)
            };
            rgba.extend_from_slice(&[r, g, b, 255]);
        }
    }
    Icon::from_rgba(rgba, S, S).expect("32x32 RGBA is a valid icon")
}
