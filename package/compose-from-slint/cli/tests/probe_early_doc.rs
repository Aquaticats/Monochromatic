use compose_from_slint::GeneratorOptions;
use compose_from_slint::reading_a_slint_file;
use i_slint_compiler::expression_tree::Expression;
use i_slint_compiler::object_tree::recurse_elem;
use std::path::PathBuf;

fn options_for(path: &str) -> GeneratorOptions {
    return GeneratorOptions {
        slint_file: PathBuf::from(path),
        component: "*".to_string(),
        kotlin_package: "test.screens".to_string(),
        output_folder: PathBuf::from("unused"),
        style_folder: None,
        app_drawn_components: Vec::new(),
    };
}

#[test]
fn probe() {
    let path = std::env::var("PROBE_FILE").expect("PROBE_FILE");
    let file = reading_a_slint_file::read(&options_for(&path)).expect("read");
    for component in file.root_document().expect("root").inner_components.clone() {
        println!("COMPONENT {} global={} base={:?}", component.id, component.is_global(), component.root_element.borrow().base_type);
        for (name, decl) in component.root_element.borrow().property_declarations.clone() {
            println!("  DECL {name}: {:?} node={:?}", decl.property_type, decl.node.as_ref().map(|n| n.to_string()));
        }
        recurse_elem(&component.root_element, &(), &mut |elem, _parent| {
            let e = elem.borrow();
            if e.id == "root" && e.property_declarations.is_empty() && e.real_bindings().next().is_none() {
                return;
            }
            println!("  ELEM id={:?} base={:?}", e.id, e.base_type);
            for (name, cell) in e.real_bindings() {
                let b = cell.borrow();
                if !b.from_source { continue; }
                println!("    BIND {name:?} span={:?} two_way={:?} expr={:?}", b.span.as_ref().map(|s| (s.span.offset, s.source_file.as_ref().map(|f| f.path().to_string()))), b.two_way_bindings, b.expression);
                if let Expression::CodeBlock(stmts) = &b.expression {
                    for (i, s) in stmts.iter().enumerate() {
                        println!("      STMT {i}: {s:?}");
                    }
                }
            }
        });
    }
}
