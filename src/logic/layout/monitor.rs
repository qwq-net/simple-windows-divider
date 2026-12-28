//! 隣接モニタの判定（Win32 非依存）。

use super::arrow::Direction;
use super::geometry::Rect;

/// `current`（モニタ矩形）から見て `direction` 方向に隣接するモニタの添字を返す。無ければ `None`。
///
/// 操作方向にあり（右なら `left >= current.right` など）、かつ垂直/水平に重なるモニタのうち最も近いものを選ぶ。
/// `current` 自身は方向条件で除外される。重なりが無いモニタは隣接とみなさない。同じ距離なら先に並ぶほうを返す。
pub fn adjacent_monitor(monitors: &[Rect], current: Rect, direction: Direction) -> Option<usize> {
    // 操作方向への距離。0 以上なら、その方向の外側にある。
    let distance = |m: Rect| match direction {
        Direction::Right => m.left - current.right,
        Direction::Left => current.left - m.right,
        Direction::Down => m.top - current.bottom,
        Direction::Up => current.top - m.bottom,
    };
    let overlaps = |m: Rect| {
        if direction.is_horizontal() {
            m.top < current.bottom && m.bottom > current.top
        } else {
            m.left < current.right && m.right > current.left
        }
    };
    monitors
        .iter()
        .enumerate()
        .filter(|&(_, &m)| distance(m) >= 0 && overlaps(m))
        .min_by_key(|&(_, &m)| distance(m))
        .map(|(i, _)| i)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mon(left: i32, top: i32, right: i32, bottom: i32) -> Rect {
        Rect { left, top, right, bottom }
    }

    #[test]
    fn finds_left_and_right_neighbours() {
        let a = mon(0, 0, 1920, 1080);
        let b = mon(1920, 0, 3840, 1080);
        let mons = [a, b];
        assert_eq!(adjacent_monitor(&mons, a, Direction::Right), Some(1));
        assert_eq!(adjacent_monitor(&mons, a, Direction::Left), None);
        assert_eq!(adjacent_monitor(&mons, b, Direction::Left), Some(0));
        assert_eq!(adjacent_monitor(&mons, b, Direction::Right), None);
    }

    #[test]
    fn finds_vertical_neighbour_and_requires_overlap() {
        let top = mon(0, 0, 1920, 1080);
        let bottom = mon(0, 1080, 1920, 2160);
        let mons = [top, bottom];
        assert_eq!(adjacent_monitor(&mons, top, Direction::Down), Some(1));
        assert_eq!(adjacent_monitor(&mons, top, Direction::Up), None);
        // 右にあるが縦に重ならない → 隣接なし
        let far = mon(1920, 5000, 3840, 6080);
        assert_eq!(adjacent_monitor(&[top, far], top, Direction::Right), None);
    }

    #[test]
    fn picks_nearest() {
        let a = mon(0, 0, 1920, 1080);
        let b = mon(1920, 0, 3840, 1080);
        let c = mon(3840, 0, 5760, 1080);
        assert_eq!(adjacent_monitor(&[a, b, c], a, Direction::Right), Some(1)); // 最も近い b
        assert_eq!(adjacent_monitor(&[a, c, b], a, Direction::Right), Some(2)); // 並び順によらない
    }
}
