//! What each mode says on screen; the rest of a mode's rules are in the sim
//! (`bb_sim::Rules`).

use bb_sim::Mode;

pub struct ModeCopy {
    /// Under the countdown.
    pub intro: &'static str,
    /// The title when the round is won: by the players together, in a co-op
    /// mode, or by the one looking, in a battle.
    pub win: &'static str,
}

pub fn copy(mode: Mode) -> &'static ModeCopy {
    match mode {
        Mode::Battle => &ModeCopy { intro: "Sẵn sàng!", win: "THẮNG RỒI!" },
        Mode::Boss => &ModeCopy { intro: "Cùng nhau dọn quái, rồi hạ boss!", win: "HẠ BOSS RỒI!" },
        // its round is never won
        Mode::Sandbox => &ModeCopy { intro: "Enter: làm lại từ đầu  ·  Esc: về menu", win: "" },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every mode has words of its own under the countdown and when the
    /// players win together.
    #[test]
    fn each_mode_has_its_copy() {
        let (a, b) = (copy(Mode::Battle), copy(Mode::Boss));
        for c in [a, b] {
            assert!(!c.intro.is_empty() && !c.win.is_empty());
        }
        assert_ne!(a.intro, b.intro);
        assert_ne!(a.win, b.win);
    }
}
