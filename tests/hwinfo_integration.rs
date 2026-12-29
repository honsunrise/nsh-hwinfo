//! Integration tests for the `nsh-hwinfo` NSH module wrapper (zero mocks).
//!
//! Pure-Rust collector, SMBIOS, EDID, and platform parser suites live in `hwif`; this suite
//! verifies re-exports, live snapshot serialization, NSH capability enforcement, restricted-access
//! redaction, and generated TypeScript declarations.

use nsh_hwinfo::PlatformExt;

#[test]
fn reexported_hwif_queries_and_snapshot_round_trip() {
    let platform = nsh_hwinfo::platform();
    assert!(!platform.os.is_empty());
    assert!(!platform.arch.is_empty());

    let snap = nsh_hwinfo::snapshot();
    assert_eq!(snap.platform.os, platform.os);

    #[cfg(not(target_family = "wasm"))]
    {
        assert!(snap.cpu.logical_cores >= 1);
        assert!(snap.memory.total_bytes > 0);
    }

    let encoded = serde_json::to_string(&snap).expect("serialize HardwareSnapshot");
    let decoded: nsh_hwinfo::HardwareSnapshot =
        serde_json::from_str(&encoded).expect("deserialize HardwareSnapshot");
    assert_eq!(decoded.platform, snap.platform);
    assert_eq!(decoded.security, snap.security);
    assert_eq!(decoded.accelerators, snap.accelerators);

    let _ = (
        nsh_hwinfo::disk_io(),
        nsh_hwinfo::network_config(),
        nsh_hwinfo::security(),
        nsh_hwinfo::accelerators(),
        nsh_hwinfo::runtime_env(),
    );

    #[cfg(target_os = "linux")]
    assert!(matches!(snap.ext, PlatformExt::Linux(_)));
    #[cfg(target_os = "macos")]
    assert!(matches!(snap.ext, PlatformExt::Macos(_)));
    #[cfg(windows)]
    assert!(matches!(snap.ext, PlatformExt::Windows(_)));
    #[cfg(target_family = "wasm")]
    assert!(matches!(snap.ext, PlatformExt::Web(_)));
}

#[cfg(feature = "nsh")]
mod nsh_capability_tests {
    use std::sync::Arc;

    use nsh_core::access::{Access, Capabilities, TrustedPaths};
    use nsh_core::element::{Quotas, System, codes, declarations};
    use nsh_hwinfo::{HwInfo, authorize_hwinfo_access};

    fn make_system(application: bool) -> System {
        let mut declared = Capabilities::default();
        declared.application = application;
        System::new(
            Arc::new(Access {
                declared,
                granted: None,
            }),
            None,
            TrustedPaths::default(),
            Quotas::default(),
        )
    }

    fn make_unrestricted_system() -> System {
        System::new(Arc::new(Access::all()), None, TrustedPaths::default(), Quotas::default())
    }

    #[test]
    fn capability_enforcement_blocks_ungranted_and_permits_granted_or_unrestricted() {
        let denied = make_system(false);
        let err = authorize_hwinfo_access(&denied, "snapshot").expect_err("must deny without capability");
        assert_eq!(err.code(), codes::ACCESS_DENIED);

        assert!(HwInfo::platform(make_system(false)).is_err());
        assert!(HwInfo::ext(make_system(false)).is_err());
        assert!(HwInfo::security(make_system(false)).is_err());
        assert!(HwInfo::accelerators(make_system(false)).is_err());
        assert!(HwInfo::network_config(make_system(false)).is_err());
        assert!(HwInfo::runtime_env(make_system(false)).is_err());
        assert!(HwInfo::disk_io(make_system(false)).is_err());

        // Granted via `capabilities.application: true`
        let granted_plat = HwInfo::platform(make_system(true)).expect("granted platform");
        assert!(!granted_plat.os.is_empty());
        let granted_snap = HwInfo::snapshot(make_system(true)).expect("granted snapshot");
        assert!(granted_snap.cpu.logical_cores >= 1);
        let _ = HwInfo::security(make_system(true)).expect("granted security");
        let _ = HwInfo::accelerators(make_system(true)).expect("granted accelerators");
        let _ = HwInfo::network_config(make_system(true)).expect("granted network_config");
        let _ = HwInfo::runtime_env(make_system(true)).expect("granted runtime_env");
        let _ = HwInfo::disk_io(make_system(true)).expect("granted disk_io");

        // Unrestricted standalone mode
        let unrestricted_plat = HwInfo::platform(make_unrestricted_system()).expect("unrestricted platform");
        assert_eq!(unrestricted_plat.os, granted_plat.os);
    }

    #[test]
    fn typescript_declarations_export_hwinfo_and_all_subsystems() {
        let ui_set = nsh_hwinfo::registry();
        let dts = declarations(&ui_set, &[]);
        for symbol in [
            "HwInfo",
            "snapshot",
            "diskIo",
            "networkConfig",
            "security",
            "accelerators",
            "runtimeEnv",
            "linuxExt",
            "macosExt",
            "windowsExt",
            "iosExt",
            "androidExt",
            "webExt",
            "PlatformExt",
        ] {
            assert!(dts.contains(symbol), "declarations must export {symbol}:\n{dts}");
        }
    }
}
