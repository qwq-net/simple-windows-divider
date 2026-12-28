//! 矢印キーによる占有範囲の操作（Win32 非依存）。
//!
//! 矢印キーは [`Grid::step`] で占有範囲を動かす:
//! - 左/右キーは列方向のみ、上/下キーは行方向のみを変え、もう一方の軸は保つ。
//! - [`StepSize::Cell`] は、幅 2 セル以上なら手前/奥の辺を 1 セル削って寄せ、幅 1 セルならその方向へ 1 セル広げる（端で停止）。
//! - [`StepSize::Half`] は、幅を半分にして寄せ、半セルまで縮んでいればその方向へ半セル広げる（端で停止）。

use super::grid::{last_unit, Grid, GridSpan, UNITS_PER_CELL};

/// 矢印キーの方向。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Direction {
    Left,
    Right,
    Up,
    Down,
}

impl Direction {
    /// 水平軸（左右）の方向か。真なら列、偽なら行を操作する。
    pub fn is_horizontal(self) -> bool {
        matches!(self, Direction::Left | Direction::Right)
    }

    /// 軸の始点側（←／↑）へ向かう方向か。偽なら終点側（→／↓）。
    pub fn is_toward_start(self) -> bool {
        matches!(self, Direction::Left | Direction::Up)
    }

    /// 反対方向（←↔→、↑↔↓）。反対方向の同時押し（最大化トリガ）を検出するのに使う。
    pub fn opposite(self) -> Direction {
        match self {
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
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

impl StepSize {
    /// この大きさで動かすときの最小幅（半セル単位）。
    fn min_width(self) -> u32 {
        match self {
            StepSize::Cell => UNITS_PER_CELL,
            StepSize::Half => 1,
        }
    }
}

impl Grid {
    /// 占有範囲 `span` に方向 `direction` の操作を 1 回適用する。左右は列軸のみ、上下は行軸のみを変える。
    ///
    /// `size` が [`StepSize::Cell`] で操作軸が半セルの位置にあるときは、範囲が掛かっているセル全体を起点にする。
    /// 端のセルで半分になっている状態から外側へ押すと、そのセル全体へ戻る。
    pub fn step(self, span: GridSpan, direction: Direction, size: StepSize) -> GridSpan {
        let toward_start = direction.is_toward_start();
        self.map_axis(span, direction.is_horizontal(), |(start, end), cells| match size {
            StepSize::Cell => {
                let cell_range = (start / UNITS_PER_CELL, end / UNITS_PER_CELL);
                let (s, e) = shrink_or_widen(cell_range, toward_start, cells - 1);
                (s * UNITS_PER_CELL, last_unit(e + 1))
            }
            StepSize::Half => halve_or_widen((start, end), toward_start, last_unit(cells)),
        })
    }

    /// 占有範囲のうち `direction` の軸だけを全幅にする（左右なら列を全占有して行は維持、上下なら行を全占有して列は維持）。
    ///
    /// 反対方向の同時押し（←→ で横軸フル、↑↓ で縦軸フル）に対応する。横軸フルと縦軸フルの両方を行えば全画面になる。
    pub fn fill_axis(self, span: GridSpan, direction: Direction) -> GridSpan {
        self.map_axis(span, direction.is_horizontal(), |_, cells| (0, last_unit(cells)))
    }

    /// 端モニタへ送るときの「着地」占有範囲。`direction` の反対側の端へ `size` の最小幅（1 セルか半セル）で置き、
    /// もう一方の軸は維持する。
    ///
    /// 右へ越える → 隣の左端、左へ → 右端、下へ → 上端、上へ → 下端。
    pub fn cross_edge_span(self, span: GridSpan, direction: Direction, size: StepSize) -> GridSpan {
        let width = size.min_width();
        self.map_axis(span, direction.is_horizontal(), |_, cells| {
            let last = last_unit(cells);
            if direction.is_toward_start() { (last + 1 - width, last) } else { (0, width - 1) }
        })
    }
}

/// 範囲 `(start, end)` を 1 だけ動かす。`max` は軸の最後の番号。
///
/// 幅 2 以上なら進む向きと反対側の端を 1 削って寄せ、幅 1 なら進む向きへ 1 広げる（端で停止）。
fn shrink_or_widen((start, end): (u32, u32), toward_start: bool, max: u32) -> (u32, u32) {
    match (start == end, toward_start) {
        (true, true) => (start.saturating_sub(1), end),
        (true, false) => (start, (end + 1).min(max)),
        (false, true) => (start, end - 1),
        (false, false) => (start + 1, end),
    }
}

/// 範囲 `(start, end)` を半分にして進む向きへ寄せる。`max` は軸の最後の番号。
///
/// 幅が奇数なら大きいほうの半分を残す（3 → 2）。幅 1 ならこれ以上縮めず、進む向きへ 1 広げる（端で停止）。
fn halve_or_widen((start, end): (u32, u32), toward_start: bool, max: u32) -> (u32, u32) {
    if start == end {
        return shrink_or_widen((start, end), toward_start, max);
    }
    let kept = (end - start + 1).div_ceil(2);
    if toward_start { (start, start + kept - 1) } else { (end + 1 - kept, end) }
}

#[cfg(test)]
mod tests {
    use super::super::grid::test_spans::{cells, units};
    use super::Direction::{Down, Left, Right, Up};
    use super::StepSize::{Cell, Half};
    use super::*;

    fn grid() -> Grid {
        Grid::new(3, 2)
    }

    #[test]
    fn is_horizontal_classifies() {
        assert!(Left.is_horizontal());
        assert!(Right.is_horizontal());
        assert!(!Up.is_horizontal());
        assert!(!Down.is_horizontal());
    }

    #[test]
    fn is_toward_start_classifies() {
        assert!(Left.is_toward_start());
        assert!(Up.is_toward_start());
        assert!(!Right.is_toward_start());
        assert!(!Down.is_toward_start());
    }

    #[test]
    fn opposite_pairs_arrows() {
        assert_eq!(Left.opposite(), Right);
        assert_eq!(Right.opposite(), Left);
        assert_eq!(Up.opposite(), Down);
        assert_eq!(Down.opposite(), Up);
    }

    /// ユーザー提示の左右シーケンス: 全幅 →←→ ■■□ →←→ ■□□ →→→ ■■□ →→→ □■□
    #[test]
    fn user_left_right_sequence() {
        let s1 = grid().step(grid().full(), Left, Cell);
        assert_eq!(s1, cells(0, 1, 0, 1)); // ■■□
        let s2 = grid().step(s1, Left, Cell);
        assert_eq!(s2, cells(0, 0, 0, 1)); // ■□□
        let s3 = grid().step(s2, Right, Cell);
        assert_eq!(s3, cells(0, 1, 0, 1)); // ■■□
        let s4 = grid().step(s3, Right, Cell);
        assert_eq!(s4, cells(1, 1, 0, 1)); // □■□
    }

    #[test]
    fn right_edge_behaviour_mirror() {
        // 右からの対称: 全幅 →→→ □■■ →→→ □□■
        assert_eq!(grid().step(grid().full(), Right, Cell), cells(1, 2, 0, 1)); // □■■
        assert_eq!(grid().step(cells(1, 2, 0, 1), Right, Cell), cells(2, 2, 0, 1)); // □□■
    }

    /// ユーザー提示の上下: 横の占有を保ったまま、両行 → 上行 になる。
    #[test]
    fn user_up_preserves_columns() {
        // ■■□/■■□ から ↑ → ■■□/□□□
        assert_eq!(grid().step(cells(0, 1, 0, 1), Up, Cell), cells(0, 1, 0, 0));
        // ■□□/■□□ から ↑ → ■□□/□□□
        assert_eq!(grid().step(cells(0, 0, 0, 1), Up, Cell), cells(0, 0, 0, 0));
        // □■□/□■□ から ↑ → □■□/□□□
        assert_eq!(grid().step(cells(1, 1, 0, 1), Up, Cell), cells(1, 1, 0, 0));
    }

    #[test]
    fn width_one_widens_then_stops_at_edge() {
        // 幅1で ← は左へ広がる、左端では停止
        assert_eq!(grid().step(cells(1, 1, 0, 1), Left, Cell), cells(0, 1, 0, 1));
        assert_eq!(grid().step(cells(0, 0, 0, 1), Left, Cell), cells(0, 0, 0, 1)); // 左端停止
        // 幅1で → は右へ広がる、右端では停止
        assert_eq!(grid().step(cells(1, 1, 0, 1), Right, Cell), cells(1, 2, 0, 1));
        assert_eq!(grid().step(cells(2, 2, 0, 1), Right, Cell), cells(2, 2, 0, 1)); // 右端停止
    }

    #[test]
    fn fill_axis_maximizes_one_axis() {
        // 下段左セル □□□/■□□ を横軸フル → 下段全幅 □□□/■■■
        assert_eq!(grid().fill_axis(cells(0, 0, 1, 1), Left), cells(0, 2, 1, 1));
        // 同セルを縦軸フル → 左列全高 ■□□/■□□
        assert_eq!(grid().fill_axis(cells(0, 0, 1, 1), Up), cells(0, 0, 0, 1));
        // 横軸フル → 縦軸フルで全画面。押した順（←→ / →←）で結果は変わらない
        let h = grid().fill_axis(cells(0, 0, 1, 1), Right);
        assert_eq!(grid().fill_axis(h, Down), grid().full());
    }

    #[test]
    fn cross_edge_span_lands_on_opposite_edge() {
        // 右へ越える: 行は維持、列は左端 1 セル
        assert_eq!(grid().cross_edge_span(cells(2, 2, 0, 1), Right, Cell), cells(0, 0, 0, 1));
        // 左へ越える: 右端 1 セル
        assert_eq!(grid().cross_edge_span(cells(0, 0, 1, 1), Left, Cell), cells(2, 2, 1, 1));
        // 下へ越える: 上端 1 セル・列維持
        assert_eq!(grid().cross_edge_span(cells(1, 1, 1, 1), Down, Cell), cells(1, 1, 0, 0));
        // 上へ越える: 下端 1 セル・列維持
        assert_eq!(grid().cross_edge_span(cells(0, 1, 0, 0), Up, Cell), cells(0, 1, 1, 1));
    }

    #[test]
    fn half_step_splits_one_cell_in_each_direction() {
        let cell = cells(1, 1, 0, 0); // 半セル単位では列 2..=3・行 0..=1
        assert_eq!(grid().step(cell, Left, Half), units(2, 2, 0, 1));
        assert_eq!(grid().step(cell, Right, Half), units(3, 3, 0, 1));
        assert_eq!(grid().step(cell, Up, Half), units(2, 3, 0, 0));
        assert_eq!(grid().step(cell, Down, Half), units(2, 3, 1, 1));
    }

    #[test]
    fn half_step_halves_current_width_down_to_half_cell() {
        // 3 列の全幅（6 半セル）→ 3 → 2 → 1。奇数幅は大きいほうの半分を残す。
        let s1 = grid().step(grid().full(), Left, Half);
        assert_eq!(s1, units(0, 2, 0, 3)); // 画面の左半分
        let s2 = grid().step(s1, Left, Half);
        assert_eq!(s2, units(0, 1, 0, 3));
        assert_eq!(grid().step(s2, Left, Half), units(0, 0, 0, 3));
        // 右寄せは右端を保つ
        assert_eq!(grid().step(s1, Right, Half), units(1, 2, 0, 3));
    }

    #[test]
    fn half_step_moves_half_cell_window_by_widening_then_halving() {
        let widened = grid().step(units(2, 2, 0, 3), Right, Half);
        assert_eq!(widened, units(2, 3, 0, 3));
        assert_eq!(grid().step(widened, Right, Half), units(3, 3, 0, 3));
        // 端では停止（呼び出し側はこれを見て隣モニタへ送る）
        assert_eq!(grid().step(units(5, 5, 0, 3), Right, Half), units(5, 5, 0, 3));
        assert_eq!(grid().step(units(0, 0, 0, 3), Left, Half), units(0, 0, 0, 3));
    }

    #[test]
    fn half_steps_on_both_axes_reach_quarter_cell() {
        let s = grid().step(cells(0, 0, 0, 0), Left, Half);
        assert_eq!(grid().step(s, Down, Half), units(0, 0, 1, 1));
    }

    #[test]
    fn cell_step_from_half_uses_touched_cells_and_keeps_other_axis() {
        // 中央セルの右半分から ← / → は、中央セル全体を起点に広げる
        assert_eq!(grid().step(units(3, 3, 0, 3), Left, Cell), cells(0, 1, 0, 1));
        assert_eq!(grid().step(units(3, 3, 0, 3), Right, Cell), cells(1, 2, 0, 1));
        // 端のセルの半分から外側へ押すと、そのセル全体へ戻る
        assert_eq!(grid().step(units(0, 0, 0, 3), Left, Cell), cells(0, 0, 0, 1));
        // 列が半セルのまま ↑ を押しても、列の占有は変わらない
        assert_eq!(grid().step(units(3, 3, 0, 3), Up, Cell), units(3, 3, 0, 1));
    }

    #[test]
    fn cross_edge_span_half_lands_on_half_cell() {
        let s = units(5, 5, 0, 1);
        assert_eq!(grid().cross_edge_span(s, Right, Half), units(0, 0, 0, 1));
        assert_eq!(grid().cross_edge_span(s, Left, Half), units(5, 5, 0, 1));
        assert_eq!(grid().cross_edge_span(s, Down, Half), units(5, 5, 0, 0));
        assert_eq!(grid().cross_edge_span(s, Up, Half), units(5, 5, 3, 3));
    }
}
