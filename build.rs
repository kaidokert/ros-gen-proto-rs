use roslibrust_codegen::{find_and_generate_ros_messages, find_and_parse_ros_messages};
use std::path::PathBuf;
use std::{env, fs};

fn main() {
    let pkg_paths = vec![
        PathBuf::from("../rcl_interfaces/builtin_interfaces"),
        PathBuf::from("../common_interfaces/std_msgs"),
        PathBuf::from("../common_interfaces/geometry_msgs"),
    ];
    let (_messages, _services, _actions) = find_and_parse_ros_messages(&pkg_paths).expect("codegen failed");
    
    let (src, watched_paths) = find_and_generate_ros_messages(pkg_paths).expect("codegen failed");
    for p in watched_paths {
        println!("cargo:rerun-if-changed={}", p.display());
    }

    let out = PathBuf::from(env::var("OUT_DIR").unwrap()).join("ros_msgs.rs");
    fs::write(&out, src.to_string()).unwrap();
    println!("cargo:rustc-env=ROS_MSGS_RS={}", out.display());
}
