use oxc_allocator::Allocator;
use oxc_ast::ast::{ExportDefaultDeclaration, ImportDeclaration, TSTypeAnnotation};
use oxc_ast_visit::{Visit, walk};
use oxc_parser::Parser;
use oxc_span::{GetSpan, SourceType, Span};

#[derive(Default)]
struct Erase {
    edits: Vec<(Span, &'static str)>,
    exported: bool,
    invalid_import: bool,
}

impl<'a> Visit<'a> for Erase {
    fn visit_import_declaration(&mut self, node: &ImportDeclaration<'a>) {
        self.invalid_import |= node.source.value != "@heph/api";
        self.edits.push((node.span, ""));
    }

    fn visit_ts_type_annotation(&mut self, node: &TSTypeAnnotation<'a>) {
        self.edits.push((node.span, ""));
    }

    fn visit_export_default_declaration(&mut self, node: &ExportDefaultDeclaration<'a>) {
        self.exported = true;
        self.edits.push((
            Span::new(node.span.start, node.declaration.span().start),
            "const definition = ",
        ));
        walk::walk_export_default_declaration(self, node);
    }
}

// Only erase syntax used by behaviour modules. AST spans keep strings, comments,
// object properties and conditional expressions intact. Boa rejects remaining TS.
pub fn compile(source: &str) -> Result<String, String> {
    let arena = Allocator::default();
    let parsed = Parser::new(&arena, source, SourceType::ts()).parse();
    if let Some(diagnostic) = parsed.diagnostics.first() {
        return Err(diagnostic.to_string());
    }
    let mut erase = Erase::default();
    erase.visit_program(&parsed.program);
    if !erase.exported || erase.invalid_import {
        return Err("expected a default export and only @heph/api imports".into());
    }
    let mut js = source.to_owned();
    erase.edits.sort_by_key(|(span, _)| span.start);
    for (span, replacement) in erase.edits.into_iter().rev() {
        js.replace_range(span.start as usize..span.end as usize, replacement);
    }
    Ok(format!(
        "((defineBehaviour) => {{ 'use strict';\n{js}\n;return definition; }})(x => x)"
    ))
}

#[test]
fn preserves_values_and_erases_annotations() {
    let js = compile(
        r#"import {defineBehaviour} from "@heph/api";
        function f(x: number[]): number { return x[0]; }
        export default defineBehaviour({name: "x: number", state: {ok: true}});"#,
    )
    .unwrap();
    assert!(js.contains("function f(x) {"));
    assert!(js.contains(r#"name: "x: number", state: {ok: true}"#));
    assert!(compile("import x from './x'; export default x").is_err());
}
