//! An id of the Nexus's own: a number, whose datom is a letter, a digit, and
//! again.

#[derive(
    rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash,
)]
pub struct Id(pub u32);

impl Id {
    /// How many there are: 23 letters and 8 digits, twice.
    pub const COUNT: u32 = 23 * 8 * 23 * 8;
}

#[cfg(feature = "datom")]
mod written {
    use datom_codec::{
        Budget, Composing, Datom, Datomizable, Error, ErrorKind, ErrorRaising, Form, Path,
    };

    use super::Id;

    const LETTERS: &str = "abcdefghjkmnpqrstuvwxyz";
    const DIGITS: &str = "23456789";
    const PLACES: [&str; 4] = [LETTERS, DIGITS, LETTERS, DIGITS];

    impl Datomizable for Id {
        fn datomize(&self, at: Path) -> Datom {
            let mut rest = self.0 as usize;
            let mut word = PLACES;
            for place in word.iter_mut().rev() {
                let digit = rest % place.len();
                rest /= place.len();
                *place = &place[digit..=digit];
            }
            Datom {
                path: at,
                form: Form::Bare(word.concat()),
            }
        }
    }

    impl Composing for Id {
        fn compose(datom: &Datom, budget: &mut Budget) -> Result<Self, Error> {
            let word = String::compose(datom, budget)?;
            let digits = word
                .chars()
                .zip(PLACES)
                .map(|(glyph, place)| place.find(glyph));
            let number = digits.zip(PLACES).try_fold(0, |number, (digit, place)| {
                Some(number * place.len() + digit?)
            });
            match number.map(u32::try_from) {
                Some(Ok(number)) if word.len() == PLACES.len() => Ok(Self(number)),
                _ => Err(Error::composition(
                    datom.path.clone(),
                    ErrorKind::Value {
                        expected: "Id".to_owned(),
                        value: word,
                    },
                )),
            }
        }
    }
}
