//! グリッドの分割数と、その上の占有範囲（Win32 非依存）。
//!
//! ウィンドウは [`Grid`]（列数 × 行数）の上で連続した範囲 [`GridSpan`] を占有する。範囲の最小単位は 1 セルを
//! 縦横それぞれ 2 等分した「半セル」。矢印キーで範囲を動かす操作は [`super::arrow`] に置く。

use super::geometry::Rect;

/// 1 セルを何単位として数えるか。占有範囲の最小単位は半セル。
pub(super) const UNITS_PER_CELL: u32 = 2;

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

/// グリッドの分割数。列数・行数とも必ず 1 以上（[`Grid::new`] が保証する）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Grid {
    columns: u32,
    rows: u32,
}

impl Grid {
    /// `columns` 列 × `rows` 行のグリッド。0 は 1 として扱う。
    pub fn new(columns: u32, rows: u32) -> Grid {
        Grid { columns: columns.max(1), rows: rows.max(1) }
    }

    /// モニタ解像度のアスペクト比（`width / height`）から分割数を選ぶ（自動分割モード用のプリセット）。
    ///
    /// 帯で判定して近似アスペクトを吸収する: `>=3.0` → 4×2（32:9 等）、`>=2.0` → 3×2（21:9 等）、
    /// `>=1.0` → 2×2（16:9 / 16:10 / 4:3 等）、`<1.0`（縦長）→ 1×2。`height` が 0 以下でも破綻しない（最低 1 として扱う）。
    pub fn for_aspect(width: i32, height: i32) -> Grid {
        let aspect = width.max(1) as f64 / height.max(1) as f64;
        if aspect >= 3.0 {
            Grid::new(4, 2)
        } else if aspect >= 2.0 {
            Grid::new(3, 2)
        } else if aspect >= 1.0 {
            Grid::new(2, 2)
        } else {
            Grid::new(1, 2)
        }
    }

    /// グリッド全体を占有する範囲（最大化相当）。
    pub fn full(self) -> GridSpan {
        GridSpan { l: 0, r: last_unit(self.columns), t: 0, b: last_unit(self.rows) }
    }

    /// 占有範囲 `span` を作業領域 `work` 上の実矩形へ変換する。隣接する範囲の境界は [`Rect::sub`] で一致する。
    pub fn rect(self, span: GridSpan, work: Rect) -> Rect {
        let columns = (self.columns * UNITS_PER_CELL) as f64;
        let rows = (self.rows * UNITS_PER_CELL) as f64;
        work.sub(
            span.l as f64 / columns,
            (span.r + 1) as f64 / columns,
            span.t as f64 / rows,
            (span.b + 1) as f64 / rows,
        )
    }

    /// `current`（ウィンドウの現在矩形）を `work` 上のグリッドに丸めて占有範囲を推定する。
    ///
    /// 矢印操作の起点を決めるために使う。軸ごとに独立に判定し、両端が半セルの境界にほぼ揃っていれば
    /// （半分のサイズで配置した状態）その位置を保つ。それ以外は各辺を最も近いセル境界に丸め、`l<=r`・`t<=b` を保証する。
    /// ほぼ全画面なら全体を占有とみなす。
    pub fn estimate_span(self, work: Rect, current: Rect) -> GridSpan {
        let (l, r) = estimate_axis(current.left - work.left, current.right - work.left, work.width(), self.columns);
        let (t, b) = estimate_axis(current.top - work.top, current.bottom - work.top, work.height(), self.rows);
        GridSpan { l, r, t, b }
    }

    /// 占有範囲の一方の軸（`horizontal` が真なら列、偽なら行）だけを `f` の結果で置き換える。もう一方の軸は保つ。
    ///
    /// `f` には、その軸の今の範囲（半セル単位・両端含む）とセル数を渡す。
    pub(super) fn map_axis(
        self, span: GridSpan, horizontal: bool, f: impl FnOnce((u32, u32), u32) -> (u32, u32),
    ) -> GridSpan {
        let mut s = span;
        if horizontal {
            (s.l, s.r) = f((s.l, s.r), self.columns);
        } else {
            (s.t, s.b) = f((s.t, s.b), self.rows);
        }
        s
    }
}

/// 分割数 `cells`（1 以上）の軸で最後の半セルの番号。
pub(super) fn last_unit(cells: u32) -> u32 {
    cells * UNITS_PER_CELL - 1
}

/// 長さ `length` を `cells` 等分した軸上で、区間 `start..end`（軸の原点からのピクセル）の占有範囲を半セル単位で推定する。
fn estimate_axis(start: i32, end: i32, length: i32, cells: u32) -> (u32, u32) {
    let cell = length.max(1) as f64 / cells as f64;
    let (start, end) = (start as f64 / cell, end as f64 / cell);

    // 半セル境界に揃っていれば、その境界の番号（軸の原点が 0）を返す。
    let half_boundary = |pos: f64| {
        let boundary = (pos * UNITS_PER_CELL as f64).round();
        let gap = (pos - boundary / UNITS_PER_CELL as f64).abs();
        (gap <= HALF_ALIGN_TOLERANCE && (0.0..=(cells * UNITS_PER_CELL) as f64).contains(&boundary))
            .then_some(boundary as u32)
    };
    if let (Some(s), Some(e)) = (half_boundary(start), half_boundary(end))
        && s < e
    {
        return (s, e - 1);
    }

    let max = cells as i64 - 1;
    let s = (start.round() as i64).clamp(0, max) as u32;
    let e = (end.round() as i64 - 1).clamp(0, max) as u32;
    (s.min(e) * UNITS_PER_CELL, last_unit(s.max(e) + 1))
}

/// テスト用の占有範囲の組み立て（[`super::arrow`] のテストと共用）。
#[cfg(test)]
pub(super) mod test_spans {
    use super::GridSpan;

    /// セル単位の範囲（両端含む）から占有範囲を作る。
    pub fn cells(l: u32, r: u32, t: u32, b: u32) -> GridSpan {
        units(l * 2, r * 2 + 1, t * 2, b * 2 + 1)
    }

    /// 半セル単位の範囲（両端含む）から占有範囲を作る。
    pub fn units(l: u32, r: u32, t: u32, b: u32) -> GridSpan {
        GridSpan { l, r, t, b }
    }
}

#[cfg(test)]
mod tests {
    use super::test_spans::{cells, units};
    use super::*;

    const WORK: Rect = Rect { left: 0, top: 0, right: 1200, bottom: 800 };

    fn grid() -> Grid {
        Grid::new(3, 2)
    }

    #[test]
    fn zero_divisions_are_treated_as_one() {
        assert_eq!(Grid::new(0, 0), Grid::new(1, 1));
        assert_eq!(Grid::new(0, 0).rect(Grid::new(0, 0).full(), WORK), WORK);
    }

    #[test]
    fn for_aspect_maps_classes() {
        assert_eq!(Grid::for_aspect(3840, 1080), Grid::new(4, 2)); // 32:9
        assert_eq!(Grid::for_aspect(3440, 1440), Grid::new(3, 2)); // 21:9
        assert_eq!(Grid::for_aspect(2560, 1080), Grid::new(3, 2)); // ~21:9
        assert_eq!(Grid::for_aspect(1920, 1080), Grid::new(2, 2)); // 16:9
        assert_eq!(Grid::for_aspect(1920, 1200), Grid::new(2, 2)); // 16:10
        assert_eq!(Grid::for_aspect(1024, 768), Grid::new(2, 2)); // 4:3
        assert_eq!(Grid::for_aspect(1080, 1920), Grid::new(1, 2)); // 縦長
    }

    #[test]
    fn for_aspect_boundaries() {
        assert_eq!(Grid::for_aspect(3000, 1000), Grid::new(4, 2)); // ちょうど 3.0
        assert_eq!(Grid::for_aspect(2000, 1000), Grid::new(3, 2)); // ちょうど 2.0
        assert_eq!(Grid::for_aspect(1000, 1000), Grid::new(2, 2)); // ちょうど 1.0（正方形）
        assert_eq!(Grid::for_aspect(999, 1000), Grid::new(1, 2)); // 1.0 未満
        assert_eq!(Grid::for_aspect(1920, 0), Grid::new(4, 2)); // height=0 でもパニックしない
    }

    #[test]
    fn full_span_is_whole_grid() {
        assert_eq!(grid().full(), cells(0, 2, 0, 1));
        assert_eq!(grid().rect(grid().full(), WORK), WORK);
    }

    #[test]
    fn rect_matches_grid_cells() {
        // ■■□/■■□ = 左2列・全行 = 幅 2/3, 全高
        assert_eq!(grid().rect(cells(0, 1, 0, 1), WORK), Rect { left: 0, top: 0, right: 800, bottom: 800 });
        // □■□（中央1列・全行）= x=[1/3,2/3]
        assert_eq!(grid().rect(cells(1, 1, 0, 1), WORK), Rect { left: 400, top: 0, right: 800, bottom: 800 });
        // 左上セル ■□□/□□□ = x=[0,1/3] y=[0,1/2]
        assert_eq!(grid().rect(cells(0, 0, 0, 0), WORK), Rect { left: 0, top: 0, right: 400, bottom: 400 });
        // 左上セルの右下 1/4
        assert_eq!(grid().rect(units(1, 1, 1, 1), WORK), Rect { left: 200, top: 200, right: 400, bottom: 400 });
    }

    #[test]
    fn estimate_full_screen_is_whole_grid() {
        assert_eq!(grid().estimate_span(WORK, WORK), cells(0, 2, 0, 1));
    }

    #[test]
    fn estimate_left_column() {
        let cur = Rect { left: 0, top: 0, right: 400, bottom: 800 }; // 左1/3 全高
        assert_eq!(grid().estimate_span(WORK, cur), cells(0, 0, 0, 1));
    }

    /// 配置した矩形から推定すると、必ず同じ占有範囲へ戻る（端数の出る作業領域でも）。
    #[test]
    fn estimate_roundtrips_every_placement() {
        let work = Rect { left: 1920, top: 31, right: 1920 + 3439, bottom: 31 + 1391 };
        for (columns, rows) in [(1, 2), (2, 2), (3, 2), (4, 2), (6, 6)] {
            let grid = Grid::new(columns, rows);
            let ranges = |cells: u32| (0..cells * 2).flat_map(move |s| (s..cells * 2).map(move |e| (s, e)));
            for (l, r) in ranges(columns) {
                for (t, b) in ranges(rows) {
                    let s = units(l, r, t, b);
                    assert_eq!(grid.estimate_span(work, grid.rect(s, work)), s);
                }
            }
        }
    }

    #[test]
    fn estimate_tolerates_minimum_size_overflow() {
        // 半セル幅 480 に対し、アプリの最小幅が 500 で右へはみ出した状態
        let work = Rect { left: 0, top: 0, right: 1920, bottom: 1040 };
        let left_half = Rect { left: 960, top: 0, right: 1460, bottom: 1040 };
        assert_eq!(Grid::new(2, 2).estimate_span(work, left_half), units(2, 2, 0, 3));
        let right_half = Rect { left: 1440, top: 0, right: 1940, bottom: 1040 };
        assert_eq!(Grid::new(2, 2).estimate_span(work, right_half), units(3, 3, 0, 3));
    }

    #[test]
    fn estimate_rounds_unaligned_window_to_cells() {
        // 半セル境界（200px 刻み）から外れた手動配置は、セル単位に丸める
        let cur = Rect { left: 90, top: 70, right: 710, bottom: 690 };
        assert_eq!(grid().estimate_span(WORK, cur), cells(0, 1, 0, 1));
        // 作業領域の外へはみ出していても範囲内に収める
        let outside = Rect { left: -300, top: -50, right: 280, bottom: 900 };
        assert_eq!(grid().estimate_span(WORK, outside), cells(0, 0, 0, 1));
    }
}
