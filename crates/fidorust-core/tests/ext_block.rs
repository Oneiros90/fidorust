use fidorust_core::serialize::serialize_document;

#[test]
fn unknown_pcb_lines_survive_a_round_trip() {
    let src = "\
[FIDOCAD]
[FIDOSHEET Foglio 1]
LI 0 0 10 10
[FIDOSHEET Board]
PA 12 34 10 10 4 0 0
[FIDOEXT pcb]
NOTE keep this
";
    let doc = fidorust_core::parse_document(src).expect("parse");
    assert_eq!(doc.warnings, 0, "ext lines must not warn");
    assert_eq!(doc.pcb_ext_lines, vec!["NOTE keep this".to_string()]);

    let out = serialize_document(&doc, None);
    assert!(out.contains("[FIDOEXT pcb]\r\nNOTE keep this\r\n"), "{out}");
    let again = fidorust_core::parse_document(&out).expect("reparse");
    assert_eq!(again.pcb_ext_lines, doc.pcb_ext_lines);
}

#[test]
fn empty_document_omits_the_pcb_block() {
    let doc = fidorust_core::parse_document("[FIDOCAD]\nLI 0 0 1 1\n").unwrap();
    let out = serialize_document(&doc, None);
    assert!(!out.contains("FIDOEXT"), "{out}");
}
