//! ROS Message to Rust Struct Generator
//!
//! This tool parses ROS message definition files (.msg) and generates plain Rust structs.
//! It handles cross-package dependencies, arrays, and proper type mapping from ROS types to Rust types.
//!
//! Features:
//! - Generates plain Rust structs with proper derives (Clone, Debug, PartialEq)
//! - Handles cross-package dependencies (e.g., std_msgs::msg::Header)
//! - Maps ROS primitive types to Rust types (int32 -> i32, string -> String, etc.)
//! - Supports arrays (both fixed-size and dynamic)
//! - Escapes Rust keywords using raw identifiers (r#type, r#match, etc.)
//! - Generates properly formatted code that passes rustfmt checks

use roslibrust_codegen::{
    find_and_parse_ros_messages, resolve_dependency_graph, ArrayType, FieldType,
};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::fs;

/// Escape Rust keywords by prefixing with r#
fn escape_ident(s: &str) -> String {
    match s {
        "type" | "match" | "loop" | "box" | "enum" | "use" | "self" | "super" | "crate"
        | "as" | "break" | "const" | "continue" | "else" | "extern" | "false" | "fn"
        | "for" | "if" | "impl" | "in" | "let" | "mod" | "move" | "mut" | "pub" | "ref"
        | "return" | "static" | "struct" | "trait" | "true" | "unsafe" | "where" | "while"
        | "async" | "await" | "dyn" => format!("r#{}", s),
        _ => s.to_string(),
    }
}

/// Map ROS scalar types to Rust types
fn map_scalar(builtin: &str) -> Option<&'static str> {
    Some(match builtin {
        "int8" | "byte" => "i8",
        "uint8" | "char" => "u8",
        "int16" => "i16",
        "uint16" => "u16",
        "int32" => "i32",
        "uint32" => "u32",
        "int64" => "i64",
        "uint64" => "u64",
        "float32" => "f32",
        "float64" => "f64",
        "bool" => "bool",
        "string" => "::std::string::String",  // Fully qualified to avoid naming conflicts
        "time" => "Time",
        "duration" => "Duration",
        _ => return None,
    })
}

/// Map constant type name to Rust type for const declarations
fn map_const_type(ros_type: &str) -> &'static str {
    match ros_type {
        "int8" | "byte" => "i8",
        "uint8" | "char" => "u8",
        "int16" => "i16",
        "uint16" => "u16",
        "int32" => "i32",
        "uint32" => "u32",
        "int64" => "i64",
        "uint64" => "u64",
        "float32" => "f32",
        "float64" => "f64",
        "bool" => "bool",
        "string" => "&'static str",  // Constants are string literals
        _ => "i32",  // fallback
    }
}

/// Convert a ROS FieldType to a Rust type string
fn rust_ty(ft: &FieldType) -> String {
    let base = if let Some(pkg) = &ft.package_name {
        // Reference to another package's type - use crate:: prefix for proper resolution
        format!("crate::{}::msg::{}", pkg, ft.field_type)
    } else if let Some(s) = map_scalar(&ft.field_type) {
        s.to_string()
    } else {
        // Unknown type, use as-is
        ft.field_type.clone()
    };

    match &ft.array_info {
        ArrayType::NotArray => base,
        ArrayType::Unbounded => format!("Vec<{}>", base),
        ArrayType::FixedLength(n) => format!("[{}; {}]", base, n),
        ArrayType::Bounded(_n) => {
            // For bounded arrays (ROS2 feature), use Vec for simplicity
            format!("Vec<{}>", base)
        }
    }
}

fn main() {
    let pkg_paths = vec![
        PathBuf::from("../rcl_interfaces/builtin_interfaces"),
        PathBuf::from("../common_interfaces/std_msgs"),
        PathBuf::from("../common_interfaces/geometry_msgs"),
        PathBuf::from("../common_interfaces/nav_msgs"),  // Added: navigation messages
        PathBuf::from("../common_interfaces/shape_msgs"),  // Added: shape messages
        PathBuf::from("../common_interfaces/trajectory_msgs"),  // Added: trajectory messages
        PathBuf::from("../common_interfaces/sensor_msgs"),  // Added: sensor messages
    ];

    println!("Parsing ROS messages...");
    let (messages, services, _actions) =
        find_and_parse_ros_messages(&pkg_paths).expect("Failed to parse messages");

    println!("Resolving dependency graph...");
    let (resolved_msgs, _resolved_srvs) =
        resolve_dependency_graph(messages.clone(), services).expect("Failed to resolve dependencies");

    println!("Found {} resolved messages", resolved_msgs.len());
    
    // Check which messages have constants
    let msgs_with_constants: Vec<_> = resolved_msgs
        .iter()
        .filter(|m| !m.get_constants().is_empty())
        .collect();
    
    if !msgs_with_constants.is_empty() {
        println!("\nMessages with constants:");
        for msg in &msgs_with_constants {
            println!("  - {}/{} ({} constants)", 
                msg.get_package_name(), 
                msg.get_short_name(),
                msg.get_constants().len()
            );
            for c in msg.get_constants() {
                println!("      {} {} = {}", c.constant_type, c.constant_name, c.constant_value);
            }
        }
        println!();
    }
    
    println!("Generating structs for all {} messages...\n", resolved_msgs.len());

    // Group by package
    let mut by_pkg: BTreeMap<String, Vec<_>> = BTreeMap::new();
    for rm in &resolved_msgs {
        by_pkg
            .entry(rm.get_package_name())
            .or_default()
            .push(rm);
    }

    let mut out = String::new();

    // Prelude with Time and Duration
    out.push_str(
        r#"// Auto-generated ROS message definitions

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Time {
    pub sec: u32,
    pub nanosec: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Duration {
    pub sec: i32,
    pub nanosec: u32,
}

"#,
    );

    // Generate modules and structs
    let pkg_count = by_pkg.len();
    for (idx, (pkg, msgs)) in by_pkg.iter().enumerate() {
        out.push_str(&format!("pub mod {} {{\n", pkg));
        out.push_str("    pub mod msg {\n");
        out.push_str(&format!("        // Package: {}\n", pkg));

        for rm in msgs {
            out.push_str(&format!("\n        /// ROS message: {}/{}\n", 
                rm.get_package_name(), rm.get_short_name()));
            out.push_str("        #[derive(Clone, Debug, PartialEq)]\n");
            
            if rm.get_fields().is_empty() {
                // Empty struct on one line
                out.push_str(&format!("        pub struct {} {{}}\n", rm.get_short_name()));
            } else {
                out.push_str(&format!("        pub struct {} {{\n", rm.get_short_name()));
                for f in rm.get_fields() {
                    out.push_str(&format!(
                        "            pub {}: {},\n",
                        escape_ident(&f.field_name),
                        rust_ty(&f.field_type)
                    ));
                }
                out.push_str("        }\n");
            }
            
            // Generate constants if any
            if !rm.get_constants().is_empty() {
                out.push_str("\n");
                out.push_str(&format!("        impl {} {{\n", rm.get_short_name()));
                for c in rm.get_constants() {
                    let rust_type = map_const_type(&c.constant_type);
                    let value = &c.constant_value.inner;
                    // For string constants, add quotes if not already present
                    let formatted_value = if rust_type == "&'static str" && !value.starts_with('"') {
                        format!("\"{}\"", value)
                    } else {
                        value.clone()
                    };
                    out.push_str(&format!(
                        "            pub const {}: {} = {};\n",
                        c.constant_name,
                        rust_type,
                        formatted_value
                    ));
                }
                out.push_str("        }\n");
            }
        }

        out.push_str("    }\n");
        out.push_str("}\n");
        
        // Add newline between modules, but not after the last one
        if idx < pkg_count - 1 {
            out.push_str("\n");
        }
    }

    // Write to file
    let output_path = PathBuf::from("generated_ros_msgs.rs");
    fs::write(&output_path, &out).expect("Failed to write output file");

    println!("✓ Generated Rust structs written to: {}", output_path.display());
    println!("\nGenerated packages:");
    for (pkg, msgs) in &by_pkg {
        println!("  - {} ({} messages)", pkg, msgs.len());
    }
    
    // Show some example messages
    println!("\n=== Sample Generated Structs ===\n");
    
    // Show a few interesting examples
    let samples = vec![
        ("std_msgs", "Bool"),
        ("std_msgs", "String"),
        ("std_msgs", "Header"),
        ("geometry_msgs", "Point"),
        ("geometry_msgs", "Pose"),
        ("builtin_interfaces", "Time"),
    ];
    
    for (pkg, name) in samples {
        if let Some(msgs) = by_pkg.get(pkg) {
            if let Some(msg) = msgs.iter().find(|m| m.get_short_name() == name) {
                println!("{}::msg::{} {{", pkg, name);
                for f in msg.get_fields() {
                    println!("    {}: {},", escape_ident(&f.field_name), rust_ty(&f.field_type));
                }
                println!("}}\n");
            }
        }
    }
    
    println!("Total lines generated: {}", out.lines().count());
    println!("\nThe generated file contains plain Rust structs that can be used directly.");
    println!("All cross-package dependencies are properly resolved.");
}
