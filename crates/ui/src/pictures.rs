//! Pictures the game makes while it runs, which the screens name as they name any texture: a seat's portrait rendered from its
//! custom head (Superd22/kjk issue 53). The screens ask for `portrait(seat)` by name. The asset lookup gives each such name an id
//! from `TextureId::PICTURES` (`id_of`), and the game draws the picture it holds for that id: the rendered portrait once it is ready,
//! and a head's outline filling in until then.
//!
//! The names hold a colon, which no resref holds, so that no file of the games can take one.

use crate::draw::TextureId;

const PORTRAIT: &str = "kjk:portrait:";

/// The name the screens give seat `seat`'s rendered portrait.
pub fn portrait(seat: u8) -> String {
    format!("{PORTRAIT}{seat}")
}

/// The picture `name` names, when it names one.
pub fn id_of(name: &str) -> Option<TextureId> {
    let seat: u8 = name.strip_prefix(PORTRAIT)?.parse().ok()?;
    Some(TextureId(TextureId::PICTURES + u32::from(seat)))
}

/// The seat whose portrait `id` is, when it is a picture's id.
pub fn seat_of(id: TextureId) -> Option<u8> {
    if id.0 >= TextureId::SCENES {
        return None;
    }
    u8::try_from(id.0.checked_sub(TextureId::PICTURES)?).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_portrait_name_reads_back_as_its_seat() {
        let id = id_of(&portrait(3)).expect("a picture's id");
        assert_eq!(seat_of(id), Some(3));
        assert_eq!(id_of("po_pmhc01"), None);
        assert_eq!(seat_of(TextureId(5)), None);
        assert_eq!(seat_of(TextureId(TextureId::SCENES)), None);
    }
}
