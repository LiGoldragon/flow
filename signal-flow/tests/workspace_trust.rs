//! A start refused for its workspace trust names the trust file, the trust
//! root and the fault, and archives and reads back as every refused start
//! does.

use signal_flow::{
    HarnessSpawnRefusal, SpawnRefusalCause, StartRejection, TrustFilePath, TrustRootPath,
    WorkspaceTrustFault, WorkspaceTrustRefusal,
};

fn untrusted(fault: WorkspaceTrustFault) -> StartRejection {
    StartRejection::HarnessSpawnRefused(HarnessSpawnRefusal {
        spawn_refusal_cause: SpawnRefusalCause::WorkspaceUntrusted(WorkspaceTrustRefusal {
            trust_file_path: TrustFilePath("/home/someone/.claude.json".into()),
            trust_root_path: TrustRootPath("/home/someone/primary".into()),
            workspace_trust_fault: fault,
        }),
        opened_thread_option: None,
    })
}

#[test]
fn a_start_refused_for_its_workspace_trust_archives_and_reads_back() {
    for fault in [
        WorkspaceTrustFault::RootUnresolved,
        WorkspaceTrustFault::RootIsHome,
        WorkspaceTrustFault::ValueNotJson,
        WorkspaceTrustFault::Unreadable,
        WorkspaceTrustFault::Unparsed,
        WorkspaceTrustFault::NotAnObject,
        WorkspaceTrustFault::Unwritten,
        WorkspaceTrustFault::ReadBackDiffers,
    ] {
        let rejection = untrusted(fault);
        let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&rejection).unwrap();
        assert_eq!(
            rkyv::from_bytes::<StartRejection, rkyv::rancor::Error>(&bytes).unwrap(),
            rejection
        );
    }
}

#[cfg(feature = "datom")]
#[test]
fn a_start_refused_for_its_workspace_trust_reads_as_datom() {
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use protos::{Compactable, Protosizable, ReaderBudget};
    let text = "HarnessSpawnRefused.{ WorkspaceUntrusted.{ «/home/someone/.claude.json» «/home/someone/primary» ReadBackDiffers } None }";
    let mut budget = Budget {
        remaining: 16384,
        reader: ReaderBudget::try_from(16384).unwrap(),
        depth: 0,
        maximum_depth: 1024,
    };
    let rejection = Potential::<StartRejection>::from(text)
        .actualize(&mut budget)
        .unwrap_or_else(|error| panic!("{text}: {error:?}"));
    assert_eq!(rejection, untrusted(WorkspaceTrustFault::ReadBackDiffers));
    let rendered = rejection.datomize(vec![]).protosize().compact();
    let mut budget = Budget {
        remaining: 16384,
        reader: ReaderBudget::try_from(16384).unwrap(),
        depth: 0,
        maximum_depth: 1024,
    };
    assert_eq!(
        Potential::<StartRejection>::from(rendered)
            .actualize(&mut budget)
            .unwrap(),
        rejection
    );
}
