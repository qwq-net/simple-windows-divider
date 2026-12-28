//! ホットキー → アクションの対応（Win32 非依存）。
//!
//! 学習コスト最小化のため、ホットキーは矢印 4 方向だけを使う。修飾キーの違いで、占有範囲を 1 セルずつ動かすか
//! 半分のサイズにするかを選ぶ（[`StepSize`]）。反対方向の同時押し（←→ / ↑↓）による軸フル化は、これらの組み合わせとして
//! `app` 側が検出する。

use crate::logic::config::schema::Hotkeys;
use crate::logic::layout::grid::{Family, StepSize};

/// ホットキー押下時に行う操作。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HotkeyAction {
    /// 矢印方向にグリッド占有範囲を動かす（左右=列軸・上下=行軸）。動かす大きさは [`StepSize`] で決まる。
    Move(Family, StepSize),
}

/// 1 つのホットキー割り当て（ログ用の名前・キーチョード・アクション）。
pub struct Binding {
    pub name: &'static str,
    pub chord: String,
    pub action: HotkeyAction,
}

/// 設定の [`Hotkeys`]（矢印 4 方向 × 1 セル移動・半分サイズ）を割り当ての並びへ展開する。順序は登録 id の割り当て順を兼ねる。
pub fn bindings(h: &Hotkeys) -> Vec<Binding> {
    use Family as F;
    use HotkeyAction::Move;
    use StepSize::{Cell, Half};
    vec![
        Binding { name: "left", chord: h.left.clone(), action: Move(F::Left, Cell) },
        Binding { name: "right", chord: h.right.clone(), action: Move(F::Right, Cell) },
        Binding { name: "up", chord: h.up.clone(), action: Move(F::Top, Cell) },
        Binding { name: "down", chord: h.down.clone(), action: Move(F::Bottom, Cell) },
        Binding { name: "half_left", chord: h.half_left.clone(), action: Move(F::Left, Half) },
        Binding { name: "half_right", chord: h.half_right.clone(), action: Move(F::Right, Half) },
        Binding { name: "half_up", chord: h.half_up.clone(), action: Move(F::Top, Half) },
        Binding { name: "half_down", chord: h.half_down.clone(), action: Move(F::Bottom, Half) },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::logic::hotkey::parse;

    #[test]
    fn covers_four_arrows_for_each_step_size() {
        assert_eq!(bindings(&Hotkeys::default()).len(), 8);
    }

    /// 既定のキーがすべて解釈でき、互いに重複しない（重複すると後から登録するほうが失敗する）。
    #[test]
    fn default_chords_are_valid_and_distinct() {
        let keys: Vec<_> = bindings(&Hotkeys::default()).iter().map(|b| parse(&b.chord).unwrap()).collect();
        for (i, k) in keys.iter().enumerate() {
            assert!(!keys[..i].contains(k), "duplicate default chord: {k:?}");
        }
    }

    #[test]
    fn maps_arrows_to_families() {
        let b = bindings(&Hotkeys::default());
        let find = |name: &str| b.iter().find(|x| x.name == name).unwrap().action;
        assert_eq!(find("left"), HotkeyAction::Move(Family::Left, StepSize::Cell));
        assert_eq!(find("right"), HotkeyAction::Move(Family::Right, StepSize::Cell));
        assert_eq!(find("up"), HotkeyAction::Move(Family::Top, StepSize::Cell));
        assert_eq!(find("down"), HotkeyAction::Move(Family::Bottom, StepSize::Cell));
        assert_eq!(find("half_left"), HotkeyAction::Move(Family::Left, StepSize::Half));
        assert_eq!(find("half_right"), HotkeyAction::Move(Family::Right, StepSize::Half));
        assert_eq!(find("half_up"), HotkeyAction::Move(Family::Top, StepSize::Half));
        assert_eq!(find("half_down"), HotkeyAction::Move(Family::Bottom, StepSize::Half));
    }

    #[test]
    fn carries_chord_strings_from_config() {
        let b = bindings(&Hotkeys::default());
        assert_eq!(b.iter().find(|x| x.name == "left").unwrap().chord, "Ctrl+Alt+Left");
        assert_eq!(b.iter().find(|x| x.name == "half_left").unwrap().chord, "Ctrl+Alt+Shift+Left");
    }
}
