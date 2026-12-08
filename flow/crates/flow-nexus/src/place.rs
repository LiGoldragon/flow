//! The Nexus's place: its sockets in Runtime, its memory in State. The Place
//! is the one every Nexus shares (translator's placement), read before any
//! socket opens from the place file,
//! `$XDG_CONFIG_HOME/nexus/<place-name>/flow-nexus.signal`, found by the place
//! name and the configuration home and by nothing else: with no place file the
//! Nexus is refused, naming the file (flow-place).

use flow_ethos::place::{NamesPlaceSockets, PlaceSockets};
pub use flow_place::{FindsFlowPlace, ReportsPlaceRefusal};
use std::path::{Path, PathBuf};
pub use translator::placement::{NexusName, Place, PlaceFileRefusal, PlaceName, Runtime, State};

/// Flow-specific launch policy beside the shared placement datom. Clients
/// and other Nexuses still read exactly the same placement contract.
pub const NATIVE_PROMPT_RECEIPT_WAIT_FILE: &str = "flow-nexus-native-prompt-receipt-wait-ms.datom";
pub const FIXED_MCP_PAIR_FILE: &str = "flow-nexus-fixed-mcp-pair.datom";

pub trait ReadsFixedMcpPair {
    fn fixed_mcp_pair(&self) -> Result<Option<crate::generated::emission::FixedMcpPair>, String>;
}

impl ReadsFixedMcpPair for PlaceName {
    fn fixed_mcp_pair(&self) -> Result<Option<crate::generated::emission::FixedMcpPair>, String> {
        use crate::generated::emission::{FixedMcpPair, NamedMcpSocket};
        use datom_codec::{Actualizing, Budget, Potential};
        use protos::ReaderBudget;
        use translator::place_file::{
            ConfigurationHome, LocatesConfigurationHome, LocatesPlaceFile,
        };

        let home = ConfigurationHome::of_process().map_err(|refusal| refusal.report())?;
        let path = home
            .place_file(&Self::nexus_name(), self)
            .map_err(|refusal| refusal.report())?
            .path
            .with_file_name(FIXED_MCP_PAIR_FILE);
        let source = match std::fs::read_to_string(&path) {
            Ok(source) => source,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(format!("{}: {error}", path.display())),
        };
        let mut budget = Budget {
            remaining: 65_536,
            reader: ReaderBudget::try_from(65_536).expect("a constant reader budget"),
            depth: 0,
            maximum_depth: 1_024,
        };
        let pair = Potential::<FixedMcpPair>::from(source)
            .actualize(&mut budget)
            .map_err(|error| format!("{}: invalid FixedMcpPair: {error:?}", path.display()))?;
        let valid = |entry: &NamedMcpSocket| {
            let name = &entry.mcp_server_name.0;
            let socket = Path::new(&entry.mcp_socket_path.0);
            !name.is_empty()
                && name
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
                && socket.is_absolute()
                && std::os::unix::net::SocketAddr::from_pathname(socket).is_ok()
        };
        if !valid(&pair.current.0)
            || !valid(&pair.next.0)
            || pair.current.0.mcp_server_name == pair.next.0.mcp_server_name
            || Path::new(&pair.current.0.mcp_socket_path.0)
                == Path::new(&pair.next.0.mcp_socket_path.0)
        {
            return Err(format!(
                "{}: expected two distinct server names and absolute socket paths",
                path.display()
            ));
        }
        Ok(Some(pair))
    }
}

pub trait ReadsNativePromptReceiptWait {
    fn native_prompt_receipt_wait(&self) -> Result<std::time::Duration, String>;
}

impl ReadsNativePromptReceiptWait for PlaceName {
    fn native_prompt_receipt_wait(&self) -> Result<std::time::Duration, String> {
        use crate::generated::emission::Milliseconds;
        use datom_codec::{Actualizing, Budget, Potential};
        use protos::ReaderBudget;
        use translator::place_file::{
            ConfigurationHome, LocatesConfigurationHome, LocatesPlaceFile,
        };

        let home = ConfigurationHome::of_process().map_err(|refusal| refusal.report())?;
        let path = home
            .place_file(&Self::nexus_name(), self)
            .map_err(|refusal| refusal.report())?
            .path
            .with_file_name(NATIVE_PROMPT_RECEIPT_WAIT_FILE);
        let source = std::fs::read_to_string(&path)
            .map_err(|error| format!("{}: {error}", path.display()))?;
        let mut budget = Budget {
            remaining: 65_536,
            reader: ReaderBudget::try_from(65_536).expect("a constant reader budget"),
            depth: 0,
            maximum_depth: 1_024,
        };
        let Milliseconds(milliseconds) = Potential::<Milliseconds>::from(source)
            .actualize(&mut budget)
            .map_err(|error| format!("{}: invalid Milliseconds: {error:?}", path.display()))?;
        let duration = u64::try_from(milliseconds)
            .ok()
            .filter(|value| *value > 0)
            .map(std::time::Duration::from_millis)
            .filter(|duration| std::time::Instant::now().checked_add(*duration).is_some())
            .ok_or_else(|| format!("{}: expected a positive representable wait", path.display()))?;
        Ok(duration)
    }
}

/// What a place lays out on disk.
pub trait LaysOutPlace {
    /// The memory's file name in State.
    const STORE_FILE: &'static str = "flow.sema";
    fn runtime_directory(&self) -> &Path;
    fn state_directory(&self) -> &Path;
    /// `<Runtime>/flow.sock`: the socket every flow this Nexus launches
    /// reports to.
    fn ordinary_socket(&self) -> PathBuf {
        PlaceSockets::ordinary_in(self.runtime_directory())
    }
    /// `<Runtime>/flow-meta.sock`.
    fn meta_socket(&self) -> PathBuf {
        PlaceSockets::meta_in(self.runtime_directory())
    }
    /// `<State>/flow.sema`.
    fn store(&self) -> PathBuf {
        self.state_directory().join(Self::STORE_FILE)
    }
}

impl LaysOutPlace for Place {
    fn runtime_directory(&self) -> &Path {
        Path::new(&self.runtime.0)
    }

    fn state_directory(&self) -> &Path {
        Path::new(&self.state.0)
    }
}

/// What a test writes so that the clients it runs find its place: the place
/// file of `self` under a configuration home, holding the Runtime the test's
/// sockets lie in.
#[cfg(test)]
pub(crate) trait WritesTestPlaceFile {
    fn write_place_file(&self, configuration_home: &Path, runtime: &Path);
}

#[cfg(test)]
impl WritesTestPlaceFile for PlaceName {
    fn write_place_file(&self, configuration_home: &Path, runtime: &Path) {
        use translator::place_file::{
            ConfigurationHome, LocatesConfigurationHome, LocatesPlaceFile, WritesPlaceFile,
        };
        ConfigurationHome::under(Some(configuration_home.as_os_str()), None)
            .expect("the configuration home")
            .place_file(&Self::nexus_name(), self)
            .expect("the place file")
            .write_place(&Place {
                place_name: self.clone(),
                runtime: Runtime(runtime.to_string_lossy().into_owned()),
                state: State(runtime.join("state").to_string_lossy().into_owned()),
            })
            .expect("the place file is written");
    }
}

#[cfg(test)]
mod tests {
    use super::{FindsFlowPlace, LaysOutPlace, Place, PlaceFileRefusal, PlaceName, Runtime, State};
    use std::path::Path;
    use translator::place_file::{
        ConfigurationHome, LocatesConfigurationHome, LocatesPlaceFile, WritesPlaceFile,
    };

    fn main_place() -> Place {
        Place {
            place_name: PlaceName("main".into()),
            runtime: Runtime("/run/user/1001/nexus/main".into()),
            state: State("/home/li/.local/state/nexus/main".into()),
        }
    }

    #[test]
    fn a_place_holds_its_sockets_in_runtime_and_its_memory_in_state() {
        let place = main_place();
        assert_eq!(
            place.ordinary_socket(),
            Path::new("/run/user/1001/nexus/main/flow.sock")
        );
        assert_eq!(
            place.meta_socket(),
            Path::new("/run/user/1001/nexus/main/flow-meta.sock")
        );
        assert_eq!(
            place.store(),
            Path::new("/home/li/.local/state/nexus/main/flow.sema")
        );
    }

    /// The place file lies in its place under the configuration home, named
    /// after the Nexus; the place it holds is the place found, and one
    /// holding another place is refused.
    #[test]
    fn the_place_is_read_from_its_place_file() {
        let configuration = tempfile::tempdir().expect("configuration home");
        let home = ConfigurationHome::under(Some(configuration.path().as_os_str()), None)
            .expect("configuration home");
        let main = PlaceName("main".into());
        let file = home
            .place_file(&PlaceName::nexus_name(), &main)
            .expect("located");
        assert_eq!(
            file.path,
            configuration.path().join("nexus/main/flow-nexus.signal")
        );
        assert!(matches!(
            main.find_flow_place_under(&home),
            Err(PlaceFileRefusal::Missing(_))
        ));
        file.write_place(&main_place()).expect("written");
        assert_eq!(main.find_flow_place_under(&home), Ok(main_place()));
        let next = PlaceName("next".into());
        let next_file = home
            .place_file(&PlaceName::nexus_name(), &next)
            .expect("located");
        std::fs::create_dir_all(next_file.path.parent().unwrap()).unwrap();
        std::fs::copy(&file.path, &next_file.path).unwrap();
        assert!(matches!(
            next.find_flow_place_under(&home),
            Err(PlaceFileRefusal::Invalid(_))
        ));
    }
}
