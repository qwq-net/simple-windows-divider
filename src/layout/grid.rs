//! グリッド占有範囲と、矢印キーによるその操作（Win32 非依存）。
//!
//! ウィンドウは `columns × rows` のグリッド上で連続した範囲 [`GridSpan`] を占有する。範囲の最小単位は
//! 1 セルを縦横それぞれ 2 等分した「半セル」で、矢印キーは [`step`] で範囲を動かす:
//! - 左/右キー（[`Family::Left`]/[`Family::Right`]）は列方向のみ、上/下キーは行方向のみを変え、もう一方の軸は保つ。
//! - [`StepSize::Cell`] は、幅 2 セル以上なら手前/奥の辺を 1 セル削って寄せ、幅 1 セルならその方向へ 1 セル広げる（端で停止）。
//! - [`StepSize::Half`] は、幅を半分にして寄せ、半セルまで縮んでいればその方向へ半セル広げる（端で停止）。

use super::geometry::Rect;

/// 矢印キーの方向。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Family {
    Left,
    Right,
    Top,
    Bottom,
}

impl Family {
    /// 水平軸（左右）の方向か。反対方向同時押し時に横軸フル/縦軸フルのどちらにするかを選ぶのに使う。
    pub fn is_horizontal(self) -> bool {
        matches!(self, Family::Left | Family::Right)
    }

    /// 軸の始点側（←／↑）へ向かう方向か。偽なら終点側（→／↓）。
    pub fn is_toward_start(self) -> bool {
        matches!(self, Family::Left | Family::Top)
    }

    /// 反対方向（←↔→、↑↔↓）。反対方向の同時押し（最大化トリガ）を検出するのに使う。
    pub fn opposite(self) -> Family {
        match self {
            Family::Left => Family::Right,
            Family::Right => Family::Left,
            Family::Top => Family::Bottom,
            Family::Bottom => Family::Top,
        }
    }
}

/// 矢印 1 押下で占有範囲を動かす大きさ。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StepSize {
    /// 1 セルずつ動かす。結果は操作した軸でセル境界に揃う。
    Cell,
    /// 今の幅（高さ）の半分にして寄せる。下限は半セル。
    Half,
}

/// 1 セルを何単位として数えるか。占有範囲の最小単位は半セル。
const UNITS_PER_CELL: u32 = 2;

/// ウィンドウの辺が半セルの境界に揃っているとみなすずれの上限（セル幅に対する比）。
///
/// 最小サイズや文字単位のサイズ制約で、指定した矩形ちょうどにならないアプリを吸収する。
const HALF_ALIGN_TOLERANCE: f64 = 1.0 / 16.0;

/// グリッド上の占有範囲。列 `l..=r`、行 `t..=b`（いずれも半セル単位・0 始まり・両端含む、`l<=r`・`t<=b`）。
///
/// セル `n` は半セル `2n` と `2n+1` にあたる。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct GridSpan {
    pub l: u32,
    pub r: u32,
    pub t: u32,
    pub b: u32,
}

impl GridSpan {
    /// グリッド全体を占有する範囲（最大化相当）。`columns`/`rows` は最低 1 として扱う。
    pub fn full(columns: u32, rows: u32) -> GridSpan {
        GridSpan { l: 0, r: last_unit(columns), t: 0, b: last_unit(rows) }
    }

    /// この占有範囲を作業領域 `work` 上の実矩形へ変換する。隣接する範囲の境界は [`Rect::sub`] で一致する。
    pub fn rect(&self, columns: u32, rows: u32, work: Rect) -> Rect {
        let c = (columns.max(1) * UNITS_PER_CELL) as f64;
        let rw = (rows.max(1) * UNITS_PER_CELL) as f64;
        work.sub(
            self.l as f64 / c,
            (self.r as f64 + 1.0) / c,
            self.t as f64 / rw,
            (self.b as f64 + 1.0) / rw,
        )
    }
}

/// 分割数 `cells` の軸で最後の半セルの番号。`cells` は最低 1 として扱う。
fn last_unit(cells: u32) -> u32 {
    cells.max(1) * UNITS_PER_CELL - 1
}

/// 軸の範囲 `(start, end)`（セル単位）を 1 セル動かす。`max` は軸の最後のセル番号。
///
/// 幅 2 以上なら進む向きと反対側の端を 1 セル削って寄せ、幅 1 なら進む向きへ 1 セル広げる（端で停止）。
fn step_cell((start, end): (u32, u32), toward_start: bool, max: u32) -> (u32, u32) {
    match (start == end, toward_start) {
        (true, true) => (start.saturating_sub(1), end),
        (true, false) => (start, (end + 1).min(max)),
        (false, true) => (start, end - 1),
        (false, false) => (start + 1, end),
    }
}

/// 軸の範囲 `(start, end)`（半セル単位）を半分にして進む向きへ寄せる。`max` は軸の最後の半セル番号。
///
/// 幅が奇数なら大きいほうの半分を残す（3 → 2）。幅が半セルならこれ以上縮めず、進む向きへ半セル広げる（端で停止）。
fn step_half((start, end): (u32, u32), toward_start: bool, max: u32) -> (u32, u32) {
    if start == end {
        return step_cell((start, end), toward_start, max);
    }
    let kept = (end - start + 1).div_ceil(2);
    if toward_start { (start, start + kept - 1) } else { (end + 1 - kept, end) }
}

/// 占有範囲 `span` に方向 `family` の操作を 1 回適用する。左右は列軸のみ、上下は行軸のみを変える。
///
/// `size` が [`StepSize::Cell`] で操作軸が半セルの位置にあるときは、範囲が掛かっているセル全体を起点にする。
/// 端のセルで半分になっている状態から外側へ押すと、そのセル全体へ戻る。
pub fn step(span: GridSpan, family: Family, size: StepSize, columns: u32, rows: u32) -> GridSpan {
    let step_axis = |(start, end): (u32, u32), cells: u32| match size {
        StepSize::Cell => {
            let cell_range = (start / UNITS_PER_CELL, end / UNITS_PER_CELL);
            let (s, e) = step_cell(cell_range, family.is_toward_start(), cells.max(1) - 1);
            (s * UNITS_PER_CELL, (e + 1) * UNITS_PER_CELL - 1)
        }
        StepSize::Half => step_half((start, end), family.is_toward_start(), last_unit(cells)),
    };
    let mut s = span;
    if family.is_horizontal() {
        (s.l, s.r) = step_axis((s.l, s.r), columns);
    } else {
        (s.t, s.b) = step_axis((s.t, s.b), rows);
    }
    s
}

/// 占有範囲の一方の軸だけを全幅にする。`horizontal` が真なら列を全占有（行は維持）、偽なら行を全占有（列は維持）。
///
/// 反対方向の同時押し（←→ で横軸フル、↑↓ で縦軸フル）に対応する。横軸フルと縦軸フルの両方を行えば全画面になる。
pub fn fill_axis(span: GridSpan, horizontal: bool, columns: u32, rows: u32) -> GridSpan {
    if horizontal {
        GridSpan { l: 0, r: last_unit(columns), ..span }
    } else {
        GridSpan { t: 0, b: last_unit(rows), ..span }
    }
}

/// `current`（ウィンドウの現在矩形）を `work` 上のグリッドに丸めて占有範囲を推定する。
///
/// 矢印操作の起点を決めるために使う。軸ごとに独立に判定し、両端が半セルの境界にほぼ揃っていれば
/// （半分のサイズで配置した状態）その位置を保つ。それ以外は各辺を最も近いセル境界に丸め、`l<=r`・`t<=b` を保証する。
/// ほぼ全画面なら全体を占有とみなす。
pub fn estimate_span(work: Rect, current: Rect, columns: u32, rows: u32) -> GridSpan {
    let (l, r) = estimate_axis(current.left - work.left, current.right - work.left, work.width(), columns);
    let (t, b) = estimate_axis(current.top - work.top, current.bottom - work.top, work.height(), rows);
    GridSpan { l, r, t, b }
}

/// 長さ `length` を `cells` 等分した軸上で、区間 `start..end`（軸の原点からのピクセル）の占有範囲を半セル単位で推定する。
fn estimate_axis(start: i32, end: i32, length: i32, cells: u32) -> (u32, u32) {
    let cells = cells.max(1);
    let cell = length.max(1) as f64 / cells as f64;
    let (start, end) = (start as f64 / cell, end as f64 / cell);

    // 半セル境界に揃っていれば、その境界の番号（軸の原点が 0）を返す。
    let half_boundary = |pos: f64| {
        let boundary = (pos * UNITS_PER_CELL as f64).round();
        let gap = (pos - boundary / UNITS_PER_CELL as f64).abs();
        (gap <= HALF_ALIGN_TOLERANCE && (0.0..=(cells * UNITS_PER_CELL) as f64).contains(&boundary))
            .then_some(boundary as u32)
    };
    if let (Some(s), Some(e)) = (half_boundary(start), half_boundary(end)) {
        if s < e {
            return (s, e - 1);
        }
    }

    let max = cells as i64 - 1;
    let s = (start.round() as i64).clamp(0, max) as u32;
    let e = (end.round() as i64 - 1).clamp(0, max) as u32;
    (s.min(e) * UNITS_PER_CELL, (s.max(e) + 1) * UNITS_PER_CELL - 1)
}

/// 端モニタへ送るときの「着地」占有範囲。`family` の反対側の端へ `size` に応じた幅/高さ（1 セルか半セル）で置き、
/// もう一方の軸は維持する。
///
/// 右へ越える → 隣の左端、左へ → 右端、下へ → 上端、上へ → 下端。行/列のうち操作軸でない側
/// （右左なら行、上下なら列）は `span` の値をそのまま使う。
pub fn cross_edge_span(span: GridSpan, family: Family, size: StepSize, columns: u32, rows: u32) -> GridSpan {
    let width = match size {
        StepSize::Cell => UNITS_PER_CELL,
        StepSize::Half => 1,
    };
    let landing = |cells: u32| {
        let last = last_unit(cells);
        if family.is_toward_start() { (last + 1 - width, last) } else { (0, width - 1) }
    };
    let mut s = span;
    if family.is_horizontal() {
        (s.l, s.r) = landing(columns);
    } else {
        (s.t, s.b) = landing(rows);
    }
    s
}

/// `current`（モニタ矩形）から見て `family` 方向に隣接するモニタの添字を返す。無ければ `None`。
///
/// 操作方向にあり（右なら `left >= current.right` など）、かつ垂直/水平に重なるモニタのうち最も近いものを選ぶ。
/// `current` 自身は方向条件で除外される。重なりが無いモニタは隣接とみなさない。
pub fn adjacent_monitor(monitors: &[Rect], current: Rect, family: Family) -> Option<usize> {
    let v_overlap = |m: Rect| m.top < current.bottom && m.bottom > current.top;
    let h_overlap = |m: Rect| m.left < current.right && m.right > current.left;
    let mut best: Option<(usize, i32)> = None;
    for (i, &m) in monitors.iter().enumerate() {
        let (in_dir, dist) = match family {
            Family::Right => (m.left >= current.right && v_overlap(m), m.left - current.right),
            Family::Left => (m.right <= current.left && v_overlap(m), current.left - m.right),
            Family::Bottom => (m.top >= current.bottom && h_overlap(m), m.top - current.bottom),
            Family::Top => (m.bottom <= current.top && h_overlap(m), current.top - m.bottom),
        };
        if in_dir && dist >= 0 && best.is_none_or(|(_, bd)| dist < bd) {
            best = Some((i, dist));
        }
    }
    best.map(|(i, _)| i)
}

/// モニタ解像度のアスペクト比（`width / height`）から分割数 `(列, 行)` を選ぶ（自動分割モード用のプリセット）。
///
/// 帯で判定して近似アスペクトを吸収する: `>=3.0` → 4×2（32:9 等）、`>=2.0` → 3×2（21:9 等）、
/// `>=1.0` → 2×2（16:9 / 16:10 / 4:3 等）、`<1.0`（縦長）→ 1×2。`height` が 0 以下でも破綻しない（最低 1 として扱う）。
pub fn grid_for_aspect(width: i32, height: i32) -> (u32, u32) {
    let aspect = width.max(1) as f64 / height.max(1) as f64;
    if aspect >= 3.0 {
        (4, 2)
    } else if aspect >= 2.0 {
        (3, 2)
    } else if aspect >= 1.0 {
        (2, 2)
    } else {
        (1, 2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const COLS: u32 = 3;
    const ROWS: u32 = 2;

    #[test]
    fn grid_for_aspect_maps_classes() {
        assert_eq!(grid_for_aspect(3840, 1080), (4, 2)); // 32:9
        assert_eq!(grid_for_aspect(3440, 1440), (3, 2)); // 21:9
        assert_eq!(grid_for_aspect(2560, 1080), (3, 2)); // ~21:9
        assert_eq!(grid_for_aspect(1920, 1080), (2, 2)); // 16:9
        assert_eq!(grid_for_aspect(1920, 1200), (2, 2)); // 16:10
        assert_eq!(grid_for_aspect(1024, 768), (2, 2)); // 4:3
        assert_eq!(grid_for_aspect(1080, 1920), (1, 2)); // 縦長
    }

    #[test]
    fn grid_for_aspect_boundaries() {
        assert_eq!(grid_for_aspect(3000, 1000), (4, 2)); // ちょうど 3.0
        assert_eq!(grid_for_aspect(2000, 1000), (3, 2)); // ちょうど 2.0
        assert_eq!(grid_for_aspect(1000, 1000), (2, 2)); // ちょうど 1.0（正方形）
        assert_eq!(grid_for_aspect(999, 1000), (1, 2)); // 1.0 未満
        assert_eq!(grid_for_aspect(1920, 0), (4, 2)); // height=0 でもパニックしない
    }

    #[test]
    fn family_is_horizontal_classifies() {
        assert!(Family::Left.is_horizontal());
        assert!(Family::Right.is_horizontal());
        assert!(!Family::Top.is_horizontal());
        assert!(!Family::Bottom.is_horizontal());
    }

    #[test]
    fn family_is_toward_start_classifies() {
        assert!(Family::Left.is_toward_start());
        assert!(Family::Top.is_toward_start());
        assert!(!Family::Right.is_toward_start());
        assert!(!Family::Bottom.is_toward_start());
    }

    #[test]
    fn family_opposite_pairs_arrows() {
        assert_eq!(Family::Left.opposite(), Family::Right);
        assert_eq!(Family::Right.opposite(), Family::Left);
        assert_eq!(Family::Top.opposite(), Family::Bottom);
        assert_eq!(Family::Bottom.opposite(), Family::Top);
    }

    fn mon(left: i32, top: i32, right: i32, bottom: i32) -> Rect {
        Rect { left, top, right, bottom }
    }

    #[test]
    fn cross_edge_span_lands_on_opposite_edge() {
        // 右へ越える: 行は維持、列は左端 1 セル
        assert_eq!(cross_edge_span(span(2, 2, 0, 1), Family::Right, StepSize::Cell, COLS, ROWS), span(0, 0, 0, 1));
        // 左へ越える: 右端 1 セル
        assert_eq!(cross_edge_span(span(0, 0, 1, 1), Family::Left, StepSize::Cell, COLS, ROWS), span(2, 2, 1, 1));
        // 下へ越える: 上端 1 セル・列維持
        assert_eq!(cross_edge_span(span(1, 1, 1, 1), Family::Bottom, StepSize::Cell, COLS, ROWS), span(1, 1, 0, 0));
        // 上へ越える: 下端 1 セル・列維持
        assert_eq!(cross_edge_span(span(0, 1, 0, 0), Family::Top, StepSize::Cell, COLS, ROWS), span(0, 1, 1, 1));
    }

    #[test]
    fn adjacent_monitor_left_right() {
        let a = mon(0, 0, 1920, 1080);
        let b = mon(1920, 0, 3840, 1080);
        let mons = [a, b];
        assert_eq!(adjacent_monitor(&mons, a, Family::Right), Some(1));
        assert_eq!(adjacent_monitor(&mons, a, Family::Left), None);
        assert_eq!(adjacent_monitor(&mons, b, Family::Left), Some(0));
        assert_eq!(adjacent_monitor(&mons, b, Family::Right), None);
    }

    #[test]
    fn adjacent_monitor_vertical_and_requires_overlap() {
        let top = mon(0, 0, 1920, 1080);
        let bottom = mon(0, 1080, 1920, 2160);
        let mons = [top, bottom];
        assert_eq!(adjacent_monitor(&mons, top, Family::Bottom), Some(1));
        assert_eq!(adjacent_monitor(&mons, top, Family::Top), None);
        // 右にあるが縦に重ならない → 隣接なし
        let far = mon(1920, 5000, 3840, 6080);
        assert_eq!(adjacent_monitor(&[top, far], top, Family::Right), None);
    }

    #[test]
    fn adjacent_monitor_picks_nearest() {
        let a = mon(0, 0, 1920, 1080);
        let b = mon(1920, 0, 3840, 1080);
        let c = mon(3840, 0, 5760, 1080);
        let mons = [a, b, c];
        assert_eq!(adjacent_monitor(&mons, a, Family::Right), Some(1)); // 最も近い b
    }

    /// セル単位の範囲（両端含む）から占有範囲を作る。
    fn span(l: u32, r: u32, t: u32, b: u32) -> GridSpan {
        half(l * 2, r * 2 + 1, t * 2, b * 2 + 1)
    }

    /// 半セル単位の範囲（両端含む）から占有範囲を作る。
    fn half(l: u32, r: u32, t: u32, b: u32) -> GridSpan {
        GridSpan { l, r, t, b }
    }

    #[test]
    fn full_span_is_whole_grid() {
        assert_eq!(GridSpan::full(COLS, ROWS), span(0, 2, 0, 1));
    }

    /// ユーザー提示の左右シーケンス: 全幅 →←→ ■■□ →←→ ■□□ →→→ ■■□ →→→ □■□
    #[test]
    fn user_left_right_sequence() {
        let s0 = GridSpan::full(COLS, ROWS); // (0,2,0,1) 全幅
        let s1 = step(s0, Family::Left, StepSize::Cell, COLS, ROWS);
        assert_eq!(s1, span(0, 1, 0, 1)); // ■■□

        let s2 = step(s1, Family::Left, StepSize::Cell, COLS, ROWS);
        assert_eq!(s2, span(0, 0, 0, 1)); // ■□□

        let s3 = step(s2, Family::Right, StepSize::Cell, COLS, ROWS);
        assert_eq!(s3, span(0, 1, 0, 1)); // ■■□

        let s4 = step(s3, Family::Right, StepSize::Cell, COLS, ROWS);
        assert_eq!(s4, span(1, 1, 0, 1)); // □■□
    }

    #[test]
    fn right_edge_behaviour_mirror() {
        // 右からの対称: 全幅 →→→ □■■ →→→ □□■
        let s0 = GridSpan::full(COLS, ROWS);
        assert_eq!(step(s0, Family::Right, StepSize::Cell, COLS, ROWS), span(1, 2, 0, 1)); // □■■
        let s1 = span(1, 2, 0, 1);
        assert_eq!(step(s1, Family::Right, StepSize::Cell, COLS, ROWS), span(2, 2, 0, 1)); // □□■
    }

    /// ユーザー提示の上下: 横の占有を保ったまま、両行 → 上行 になる。
    #[test]
    fn user_up_preserves_columns() {
        // ■■□/■■□ から ↑ → ■■□/□□□
        assert_eq!(step(span(0, 1, 0, 1), Family::Top, StepSize::Cell, COLS, ROWS), span(0, 1, 0, 0));
        // ■□□/■□□ から ↑ → ■□□/□□□
        assert_eq!(step(span(0, 0, 0, 1), Family::Top, StepSize::Cell, COLS, ROWS), span(0, 0, 0, 0));
        // □■□/□■□ から ↑ → □■□/□□□
        assert_eq!(step(span(1, 1, 0, 1), Family::Top, StepSize::Cell, COLS, ROWS), span(1, 1, 0, 0));
    }

    #[test]
    fn width_one_widens_then_stops_at_edge() {
        // 幅1で ← は左へ広がる、左端では停止
        assert_eq!(step(span(1, 1, 0, 1), Family::Left, StepSize::Cell, COLS, ROWS), span(0, 1, 0, 1));
        assert_eq!(step(span(0, 0, 0, 1), Family::Left, StepSize::Cell, COLS, ROWS), span(0, 0, 0, 1)); // 左端停止
        // 幅1で → は右へ広がる、右端では停止
        assert_eq!(step(span(1, 1, 0, 1), Family::Right, StepSize::Cell, COLS, ROWS), span(1, 2, 0, 1));
        assert_eq!(step(span(2, 2, 0, 1), Family::Right, StepSize::Cell, COLS, ROWS), span(2, 2, 0, 1)); // 右端停止
    }

    #[test]
    fn span_rect_matches_grid_cells() {
        let work = Rect { left: 0, top: 0, right: 1200, bottom: 800 };
        // ■■□/■■□ = 左2列・全行 = 幅 2/3, 全高
        assert_eq!(span(0, 1, 0, 1).rect(COLS, ROWS, work), Rect { left: 0, top: 0, right: 800, bottom: 800 });
        // □■□（中央1列・全行）= x=[1/3,2/3]
        assert_eq!(span(1, 1, 0, 1).rect(COLS, ROWS, work), Rect { left: 400, top: 0, right: 800, bottom: 800 });
        // 左上セル ■□□/□□□ = x=[0,1/3] y=[0,1/2]
        assert_eq!(span(0, 0, 0, 0).rect(COLS, ROWS, work), Rect { left: 0, top: 0, right: 400, bottom: 400 });
    }

    #[test]
    fn estimate_full_screen_is_whole_grid() {
        let work = Rect { left: 0, top: 0, right: 1200, bottom: 800 };
        assert_eq!(estimate_span(work, work, COLS, ROWS), span(0, 2, 0, 1));
    }

    #[test]
    fn estimate_left_column() {
        let work = Rect { left: 0, top: 0, right: 1200, bottom: 800 };
        let cur = Rect { left: 0, top: 0, right: 400, bottom: 800 }; // 左1/3 全高
        assert_eq!(estimate_span(work, cur, COLS, ROWS), span(0, 0, 0, 1));
    }

    #[test]
    fn fill_axis_maximizes_one_axis() {
        // 下段左セル □□□/■□□ (0,0,1,1) を横軸フル → 下段全幅 □□□/■■■ (0,2,1,1)
        assert_eq!(fill_axis(span(0, 0, 1, 1), true, COLS, ROWS), span(0, 2, 1, 1));
        // 同セルを縦軸フル → 左列全高 ■□□/■□□ (0,0,0,1)
        assert_eq!(fill_axis(span(0, 0, 1, 1), false, COLS, ROWS), span(0, 0, 0, 1));
        // 横軸フル → 縦軸フルで全画面
        let h = fill_axis(span(0, 0, 1, 1), true, COLS, ROWS);
        assert_eq!(fill_axis(h, false, COLS, ROWS), GridSpan::full(COLS, ROWS));
    }

    #[test]
    fn half_step_splits_one_cell_in_each_direction() {
        let cell = span(1, 1, 0, 0); // 半セル単位では列 2..=3・行 0..=1
        assert_eq!(step(cell, Family::Left, StepSize::Half, COLS, ROWS), half(2, 2, 0, 1));
        assert_eq!(step(cell, Family::Right, StepSize::Half, COLS, ROWS), half(3, 3, 0, 1));
        assert_eq!(step(cell, Family::Top, StepSize::Half, COLS, ROWS), half(2, 3, 0, 0));
        assert_eq!(step(cell, Family::Bottom, StepSize::Half, COLS, ROWS), half(2, 3, 1, 1));
    }

    #[test]
    fn half_step_halves_current_width_down_to_half_cell() {
        // 3 列の全幅（6 半セル）→ 3 → 2 → 1。奇数幅は大きいほうの半分を残す。
        let s1 = step(GridSpan::full(COLS, ROWS), Family::Left, StepSize::Half, COLS, ROWS);
        assert_eq!(s1, half(0, 2, 0, 3)); // 画面の左半分
        let s2 = step(s1, Family::Left, StepSize::Half, COLS, ROWS);
        assert_eq!(s2, half(0, 1, 0, 3));
        let s3 = step(s2, Family::Left, StepSize::Half, COLS, ROWS);
        assert_eq!(s3, half(0, 0, 0, 3));
        // 右寄せは右端を保つ
        assert_eq!(step(s1, Family::Right, StepSize::Half, COLS, ROWS), half(1, 2, 0, 3));
    }

    #[test]
    fn half_step_moves_half_cell_window_by_widening_then_halving() {
        let widened = step(half(2, 2, 0, 3), Family::Right, StepSize::Half, COLS, ROWS);
        assert_eq!(widened, half(2, 3, 0, 3));
        assert_eq!(step(widened, Family::Right, StepSize::Half, COLS, ROWS), half(3, 3, 0, 3));
        // 端では停止（呼び出し側はこれを見て隣モニタへ送る）
        assert_eq!(step(half(5, 5, 0, 3), Family::Right, StepSize::Half, COLS, ROWS), half(5, 5, 0, 3));
        assert_eq!(step(half(0, 0, 0, 3), Family::Left, StepSize::Half, COLS, ROWS), half(0, 0, 0, 3));
    }

    #[test]
    fn half_steps_on_both_axes_reach_quarter_cell() {
        let s = step(span(0, 0, 0, 0), Family::Left, StepSize::Half, COLS, ROWS);
        assert_eq!(step(s, Family::Bottom, StepSize::Half, COLS, ROWS), half(0, 0, 1, 1));
    }

    #[test]
    fn cell_step_from_half_uses_touched_cells_and_keeps_other_axis() {
        // 中央セルの右半分から ← / → は、中央セル全体を起点に広げる
        assert_eq!(step(half(3, 3, 0, 3), Family::Left, StepSize::Cell, COLS, ROWS), span(0, 1, 0, 1));
        assert_eq!(step(half(3, 3, 0, 3), Family::Right, StepSize::Cell, COLS, ROWS), span(1, 2, 0, 1));
        // 端のセルの半分から外側へ押すと、そのセル全体へ戻る
        assert_eq!(step(half(0, 0, 0, 3), Family::Left, StepSize::Cell, COLS, ROWS), span(0, 0, 0, 1));
        // 列が半セルのまま ↑ を押しても、列の占有は変わらない
        assert_eq!(step(half(3, 3, 0, 3), Family::Top, StepSize::Cell, COLS, ROWS), half(3, 3, 0, 1));
    }

    #[test]
    fn cross_edge_span_half_lands_on_half_cell() {
        let s = half(5, 5, 0, 1);
        assert_eq!(cross_edge_span(s, Family::Right, StepSize::Half, COLS, ROWS), half(0, 0, 0, 1));
        assert_eq!(cross_edge_span(s, Family::Left, StepSize::Half, COLS, ROWS), half(5, 5, 0, 1));
        assert_eq!(cross_edge_span(s, Family::Bottom, StepSize::Half, COLS, ROWS), half(5, 5, 0, 0));
        assert_eq!(cross_edge_span(s, Family::Top, StepSize::Half, COLS, ROWS), half(5, 5, 3, 3));
    }

    /// 配置した矩形から推定すると、必ず同じ占有範囲へ戻る（端数の出る作業領域でも）。
    #[test]
    fn estimate_roundtrips_every_placement() {
        let work = Rect { left: 1920, top: 31, right: 1920 + 3439, bottom: 31 + 1391 };
        for (cols, rows) in [(1, 2), (2, 2), (3, 2), (4, 2), (6, 6)] {
            let ranges = |cells: u32| (0..cells * 2).flat_map(move |s| (s..cells * 2).map(move |e| (s, e)));
            for (l, r) in ranges(cols) {
                for (t, b) in ranges(rows) {
                    let s = half(l, r, t, b);
                    assert_eq!(estimate_span(work, s.rect(cols, rows, work), cols, rows), s);
                }
            }
        }
    }

    #[test]
    fn estimate_tolerates_minimum_size_overflow() {
        // 半セル幅 480 に対し、アプリの最小幅が 500 で右へはみ出した状態
        let work = Rect { left: 0, top: 0, right: 1920, bottom: 1040 };
        let left_half = Rect { left: 960, top: 0, right: 1460, bottom: 1040 };
        assert_eq!(estimate_span(work, left_half, 2, 2), half(2, 2, 0, 3));
        let right_half = Rect { left: 1440, top: 0, right: 1940, bottom: 1040 };
        assert_eq!(estimate_span(work, right_half, 2, 2), half(3, 3, 0, 3));
    }

    #[test]
    fn estimate_rounds_unaligned_window_to_cells() {
        let work = Rect { left: 0, top: 0, right: 1200, bottom: 800 };
        // 半セル境界（200px 刻み）から外れた手動配置は、セル単位に丸める
        let cur = Rect { left: 90, top: 70, right: 710, bottom: 690 };
        assert_eq!(estimate_span(work, cur, COLS, ROWS), span(0, 1, 0, 1));
        // 作業領域の外へはみ出していても範囲内に収める
        let outside = Rect { left: -300, top: -50, right: 280, bottom: 900 };
        assert_eq!(estimate_span(work, outside, COLS, ROWS), span(0, 0, 0, 1));
    }
}
