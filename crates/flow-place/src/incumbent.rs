//! Optional one-peer configuration of the new place. It contains no owners.
use datom_codec::{Actualizing, Budget, Potential};
use std::{
    path::{Path, PathBuf},
    time::Duration,
};

#[derive(datom_codec::Datomizable, datom_codec::Composing)]
struct IncumbentDatom {
    socket: String,
    handshake_milliseconds: i64,
}

#[derive(Clone, Debug)]
pub struct Incumbent {
    pub socket: String,
    pub handshake_timeout: Duration,
}

pub trait ReadsIncumbent {
    fn incumbent(&self, local_socket: &Path) -> Result<Option<Incumbent>, String>;
}

impl ReadsIncumbent for Path {
    fn incumbent(&self, local_socket: &Path) -> Result<Option<Incumbent>, String> {
        let file = self.join("flow-incumbent.datom");
        let source = match std::fs::read_to_string(&file) {
            Ok(source) => source,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(format!("{}: {error}", file.display())),
        };
        let mut budget = Budget {
            remaining: 4096,
            reader: protos::ReaderBudget::try_from(4096).expect("constant reader budget"),
            depth: 0,
            maximum_depth: 8,
        };
        let declaration = Potential::<IncumbentDatom>::from(source)
            .actualize(&mut budget)
            .map_err(|error| format!("{}: {error:?}", file.display()))?;
        let socket = PathBuf::from(&declaration.socket);
        let milliseconds = u64::try_from(declaration.handshake_milliseconds)
            .ok()
            .filter(|time| *time > 0)
            .ok_or_else(|| format!("{}: greeting timeout must be positive", file.display()))?;
        if !socket.is_absolute() || socket == local_socket {
            return Err(format!(
                "{}: expected another absolute ordinary socket",
                file.display()
            ));
        }
        Ok(Some(Incumbent {
            socket: declaration.socket,
            handshake_timeout: Duration::from_millis(milliseconds),
        }))
    }
}
