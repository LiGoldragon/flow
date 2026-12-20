use datom_codec::{Actualizing, Budget, Datomizable, Potential};
use flow_nexus::place::{
    FindsFlowPlace, LaysOutPlace, MatrixPlacement, PlaceName, PlacesMatrix, ReadsFixedMcpPair,
    ReadsNativePromptReceiptWait, ReadsStoreBackupDirectory, ReadsSuccessorPlace,
    ReportsPlaceRefusal,
};
use flow_nexus::store::StoreError;
use flow_nexus::store_backup::{BuildsStoreBackup, StoreBackup};
use flow_nexus::switch_process::{FlowProcessStart, ProcessFailure, ServesFlowProcess};
use flow_nexus::{TerminationSignals, WatchesTerminationSignals};
use protos::{Compactable, Protosizable, ReaderBudget};
use std::{path::Path, process::ExitCode};

/// `--version` is the only command that runs without a place name.
trait AnswersVersion {
    fn version_answer(&self) -> Option<String>;
}

impl AnswersVersion for [String] {
    fn version_answer(&self) -> Option<String> {
        match self {
            [only] if only == "--version" => {
                Some(format!("flow-nexus {}", env!("CARGO_PKG_VERSION")))
            }
            _ => None,
        }
    }
}

/// A Nexus is started with one datom, its place's name. Its place, where
/// its sockets and its memory are, is read from its place file before any
/// socket opens, and by nothing else: with no place file the Nexus is
/// refused, naming the file. The executable holds no configuration, and a new
/// memory starts unconfigured.
trait ParsesPlaceName {
    fn parse_place_name(&self) -> Result<PlaceName, String>;
}

impl ParsesPlaceName for [String] {
    fn parse_place_name(&self) -> Result<PlaceName, String> {
        let [source] = self else {
            return Err("usage: flow-nexus-daemon «place-name»".into());
        };
        let mut budget = Budget {
            remaining: 65_536,
            reader: ReaderBudget::try_from(65_536).expect("a constant reader budget"),
            depth: 0,
            maximum_depth: 1_024,
        };
        Potential::<String>::from(source.clone())
            .actualize(&mut budget)
            .map(PlaceName)
            .map_err(|error| format!("invalid place name datom: {error:?}"))
    }
}

/// A place's two directories are declared by the environment and shared
/// with every other Nexus at the place: the Nexus finds them and never makes
/// or removes them.
trait FindsPlaceDirectory {
    /// The directory exists; otherwise the Nexus does not start.
    fn find(&self, place_name: &str) -> Result<(), String>;
}

impl FindsPlaceDirectory for Path {
    fn find(&self, place_name: &str) -> Result<(), String> {
        if self.is_dir() {
            Ok(())
        } else {
            Err(format!(
                "place {place_name}: {} is not a directory; the place is declared by the environment",
                self.display()
            ))
        }
    }
}

fn main() -> ExitCode {
    let arguments = std::env::args().skip(1).collect::<Vec<_>>();
    if let Some(version) = arguments.version_answer() {
        println!("{version}");
        return ExitCode::SUCCESS;
    }
    // Before any thread starts, so a stop always reaches the watching thread.
    let signals = TerminationSignals::block();
    let place_name = match arguments.parse_place_name() {
        Ok(place_name) => place_name,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };
    let place = match place_name.find_flow_place() {
        Ok(place) => place,
        Err(refusal) => {
            eprintln!("flow-nexus: {}", refusal.report());
            return ExitCode::FAILURE;
        }
    };
    for directory in [place.runtime_directory(), place.state_directory()] {
        if let Err(error) = directory.find(&place.place_name.0) {
            eprintln!("flow-nexus: {error}");
            return ExitCode::FAILURE;
        }
    }
    let receipt_wait = match place_name.native_prompt_receipt_wait() {
        Ok(receipt_wait) => receipt_wait,
        Err(error) => {
            eprintln!("flow-nexus: {error}");
            return ExitCode::FAILURE;
        }
    };
    let fixed_mcp_pair = match place_name.fixed_mcp_pair() {
        Ok(pair) => pair,
        Err(error) => {
            eprintln!("flow-nexus: {error}");
            return ExitCode::FAILURE;
        }
    };
    let placement = match MatrixPlacement::at(&place) {
        Ok(placement) => placement,
        Err(error) => {
            eprintln!("flow-nexus: {error}");
            return ExitCode::FAILURE;
        }
    };
    let successor = match place_name.switch_successor(&placement) {
        Ok(successor) => successor,
        Err(error) => {
            eprintln!("flow-nexus: {error}");
            return ExitCode::FAILURE;
        }
    };
    let ordinary_matrix = match placement.read() {
        Ok(path) => path,
        Err(error) => {
            eprintln!("flow-nexus: {error}");
            return ExitCode::FAILURE;
        }
    };
    let backup = if successor.is_some() {
        None
    } else {
        match (
            place_name.store_backup_directory(),
            place_name.store_backup_directory_file(),
        ) {
            (Ok(directory), Ok(declaration)) => Some(StoreBackup::new(
                ordinary_matrix.clone(),
                directory,
                declaration,
            )),
            (Err(error), _) | (_, Err(error)) => {
                eprintln!("flow-nexus: {error}");
                return ExitCode::FAILURE;
            }
        }
    };
    let start = FlowProcessStart {
        place,
        placement,
        ordinary_matrix,
        receipt_wait,
        fixed_mcp: fixed_mcp_pair,
        successor,
        backup,
    };
    match start.run(&signals) {
        Ok(()) => ExitCode::SUCCESS,
        Err(ProcessFailure::Store(StoreError::UnrecognizedMemory { path, reason })) => {
            StartupRefusal::report_unrecognized_store(&path, &reason);
            ExitCode::FAILURE
        }
        Err(error) => {
            eprintln!("flow-nexus: {error}");
            ExitCode::FAILURE
        }
    }
}

/// A store this Flow does not open, refused as one typed datom.
struct StartupRefusal;

trait RefusesStartup {
    fn start_store_refusal_datom(path: &str, reason: &str) -> Result<String, String> {
        let path = path.to_owned().datomize(vec![]).protosize().compact();
        let reason = reason.to_owned().datomize(vec![]).protosize().compact();
        // The refusal is one StoreRefusal datom: the path, then the reason.
        let source = format!("{{ {path} {reason} }}");
        let mut budget = Budget {
            remaining: 65_536,
            reader: ReaderBudget::try_from(65_536).expect("a constant reader budget"),
            depth: 0,
            maximum_depth: 1_024,
        };
        Potential::<flow_ethos::StoreRefusal>::from(source)
            .actualize(&mut budget)
            .map(|refusal| refusal.datomize(vec![]).protosize().compact())
            .map_err(|error| format!("cannot encode typed Flow Start refusal: {error:?}"))
    }

    fn report_unrecognized_store(path: &str, reason: &str) {
        match StartupRefusal::start_store_refusal_datom(path, reason) {
            Ok(refusal) => println!("{refusal}"),
            Err(error) => eprintln!("flow-nexus: {error}"),
        }
    }
}

impl RefusesStartup for StartupRefusal {}

#[cfg(test)]
mod tests {
    use super::{AnswersVersion, ParsesPlaceName, RefusesStartup, StartupRefusal};
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use flow_nexus::place::PlaceName;
    use protos::{Compactable, Protosizable, ReaderBudget};

    #[test]
    fn version_answers_the_cargo_package_version() {
        assert_eq!(
            (&["--version".to_owned()] as &[String]).version_answer(),
            Some(format!("flow-nexus {}", env!("CARGO_PKG_VERSION")))
        );
        assert_eq!((&[] as &[String]).version_answer(), None);
        assert_eq!(
            (&["--version".to_owned(), "x".to_owned()] as &[String]).version_answer(),
            None
        );
    }

    /// The Nexus is started with one datom, its place's name, as the shell
    /// writes it: no Runtime, State or override beside it.
    #[test]
    fn a_nexus_is_started_with_one_place_name_datom() {
        let main = PlaceName("main".into());
        for literal in ["main", "«main»"] {
            assert_eq!([literal.to_owned()].parse_place_name().unwrap(), main);
        }
        let datom = translator::encode(&main);
        assert_eq!([datom.clone()].parse_place_name().unwrap(), main);
        assert!([datom, "next".into()].parse_place_name().is_err());
        assert!(Vec::<String>::new().parse_place_name().is_err());
        assert!(
            ["{ main /run/user/1001/nexus/main /home/li/.local/state/nexus/main }".into()]
                .parse_place_name()
                .is_err(),
            "the earlier place datom is no place name"
        );
    }

    #[test]
    fn unrecognized_store_refusal_is_one_typed_datom_with_its_path_and_reason() {
        let refusal = StartupRefusal::start_store_refusal_datom(
            "/home/test/old flow.sema",
            "Sema schema version is Some(1), expected 2",
        )
        .expect("Start refusal is an authored Flow datom");
        let mut budget = Budget {
            remaining: 65_536,
            reader: ReaderBudget::try_from(65_536).expect("a constant reader budget"),
            depth: 0,
            maximum_depth: 1_024,
        };
        let parsed = Potential::<flow_ethos::StoreRefusal>::from(refusal.clone())
            .actualize(&mut budget)
            .expect("refusal datom parses as the authored type");
        assert!(refusal.starts_with("{ "));
        assert!(!refusal.starts_with("Store."));
        assert!(!refusal.starts_with("StartRefusal."));
        assert!(!refusal.starts_with("Refused.Store."));
        assert_eq!(
            parsed.datomize(vec![]).protosize().compact(),
            refusal,
            "the path with spaces and the exact observed reason survive canonical output"
        );
    }
}
