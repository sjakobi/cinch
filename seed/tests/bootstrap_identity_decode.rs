//! The object loader checks canonical spelling, while the exporter accepts escaped plain bytes.
mod common;

#[test]
fn global_identity_boundaries_and_utf8() {
    let empty = "!empty encoded defining identity|-";
    let invalid = "!invalid encoded defining identity|-";
    let cases = [
        ("i.A$2e$c3$a9$e2$86$92$f0$90$8d$88", "A.é→𐍈|A.é→𐍈"),
        ("m.A$2eB.f$2dg", "A.B.f-g|-"),
        ("i.$41", "A|-"),
        ("i.", "!empty encoded defining identity|"),
        ("m..x", empty),
        ("m.A.", empty),
        ("m.A", "!source defining identity has no member|-"),
        ("m.$ff.", invalid),
        ("m.A.a.b", invalid),
        ("m.$2.x", invalid),
        ("m.$c3.$a9", invalid),
        ("i.$c0$af", invalid),
        ("i.$ed$a0$80", invalid),
        ("i.$f4$90$80$80", invalid),
        ("i.$e2$86", invalid),
        ("i.$2E", invalid),
        ("i.é", invalid),
        ("i.a$", invalid),
        ("#effect.m.X.y", "X.y|-"),
        ("#kernel.ForeignIO", "IO|-"),
        ("main", "Main.main|-"),
    ];
    let source = common::cinch_corpus::source(
        "bootstrap_identity_decode", "global_identity_boundaries_and_utf8",
    );
    let dir = common::project("identity_decode", &[("Main.cinch", source)]);
    let exe = common::build_executable(&dir, "Main.cinch", "decode").expect("build identity readers");
    let run = std::process::Command::new(exe)
        .current_dir(&dir)
        .env("CINCH_LEAK_CHECK", "1")
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let report = common::read_output(&dir, "report.txt");
    assert_eq!(report.lines().count(), cases.len());
    for ((name, expected), actual) in cases.iter().zip(report.lines()) {
        assert_eq!(*expected, actual, "decoding {name}");
    }
    common::cleanup(&dir);
}
