//! 機能 B: 矢印ホットキーによるグリッド配置。
//!
//! [`on_arrow`] が入口で、占有範囲を 1 セル動かすか半分のサイズにして寄せる（端では隣モニタへ送る）。反対方向同時押しなら
//! 軸をフル化する。
//! 起点はウィンドウの現在矩形から推定する。介入してよいかの判定（[`crate::win::guard`]）は呼び出し側
//! [`super::App`] が済ませてからここへ入る前提。

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_DOWN, VK_LEFT, VK_RIGHT, VK_UP};

use crate::logic::config::schema::GridConfig;
use crate::logic::layout::arrow::{Direction, StepSize};
use crate::logic::layout::geometry::Rect;
use crate::logic::layout::grid::{Grid, GridSpan};
use crate::logic::layout::monitor::adjacent_monitor;
use crate::win::monitor::{self, MonitorInfo};
use crate::win::window_ops;

/// 矢印 1 押下を処理する。押下の瞬間に反対方向キーも押されていれば同時押し＝軸のフル化、そうでなければ単独移動。
///
/// `hwnd` は介入可否判定（[`crate::win::guard::should_intervene`]）を通過済みの対象ウィンドウ。待ち時間を
/// 入れず即座に判定するため、単独押しに遅延は乗らない（反対方向は [`GetAsyncKeyState`] で判定）。同時押しの結果は
/// `size` によらず同じで、2 軸とも行えば全画面になる。
///
/// 単独移動で端からこれ以上動けない（占有が変わらない＝端にあり、その軸が `size` の最小幅）とき、操作方向に
/// 隣モニタがあればその反対側の端へ送る。隣が無ければその場に置き直す（実質無変化）。
pub fn on_arrow(cfg: &GridConfig, hwnd: HWND, direction: Direction, size: StepSize) {
    // 同時押しは押下の瞬間で判定する。最大化の解除などで時間が経つ前に調べておく。
    let both_pressed = is_arrow_down(direction.opposite());
    let Some(mon) = monitor::monitor_for_window(hwnd) else {
        return;
    };
    let grid = cfg.grid_for(mon.full);
    let base = base_span(hwnd, grid, mon.work_area);

    if both_pressed {
        place(hwnd, grid, grid.fill_axis(base, direction), mon.work_area);
        return;
    }
    let next = grid.step(base, direction, size);
    if next == base && let Some(adjacent) = adjacent_to(&mon, direction) {
        place(hwnd, grid, grid.cross_edge_span(base, direction, size), adjacent.work_area);
    } else {
        place(hwnd, grid, next, mon.work_area);
    }
}

/// 操作の起点となる占有範囲を求める。最大化中のウィンドウは最大化を解除し、全グリッド占有を起点にする
/// （最大化から ← で `■■□` などになる）。
///
/// それ以外はウィンドウの現在矩形から最も近い格子を推定する（自分の配置は見えるウィンドウの縁がセルに合うため、
/// 推定で正確に戻る）。
fn base_span(hwnd: HWND, grid: Grid, work: Rect) -> GridSpan {
    if window_ops::restore_if_maximized(hwnd) {
        return grid.full();
    }
    let current = window_ops::window_visible_rect(hwnd).unwrap_or(work);
    grid.estimate_span(work, current)
}

/// モニタ `current` の `direction` 方向に隣接するモニタ。無ければ `None`。
fn adjacent_to(current: &MonitorInfo, direction: Direction) -> Option<MonitorInfo> {
    let mut monitors = monitor::enumerate();
    let fulls: Vec<Rect> = monitors.iter().map(|m| m.full).collect();
    adjacent_monitor(&fulls, current.full, direction).map(|i| monitors.swap_remove(i))
}

/// 占有範囲 `span` を `work` 上の矩形へ適用する。能動的なウィンドウ操作はここに集約する。
fn place(hwnd: HWND, grid: Grid, span: GridSpan, work: Rect) {
    if let Err(e) = window_ops::set_window_rect(hwnd, grid.rect(span, work)) {
        tracing::warn!("place: set_window_rect failed: {e}");
    }
}

/// `direction` の矢印キーが今この瞬間に押されているか。
///
/// 反対方向の同時押し（←+→ / ↑+↓）を待ち時間ゼロで検出するために、[`GetAsyncKeyState`] の最上位ビット
/// （押下中なら i16 が負）を見る。低レベルフックや注入は使わない文書化 API。
fn is_arrow_down(direction: Direction) -> bool {
    let vk = match direction {
        Direction::Left => VK_LEFT,
        Direction::Right => VK_RIGHT,
        Direction::Up => VK_UP,
        Direction::Down => VK_DOWN,
    };
    unsafe { GetAsyncKeyState(i32::from(vk.0)) < 0 }
}
