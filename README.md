# ROS Test Gen - ROS Message to Rust Struct Generator

A tool to generate plain Rust structs from ROS (Robot Operating System) message definition files (`.msg`).

## Usage

### Generate Structs

```bash
cargo run
```

This will:
1. Parse ROS message files from the configured package directories
2. Resolve all dependencies between messages
3. Generate Rust structs in `generated_ros_msgs.rs`

### Run Integration Tests

```bash
cargo test
```

This runs comprehensive integration tests that verify:
- Basic struct creation and field access
- Nested struct composition (Pose with Point and Quaternion)
- Cross-package dependencies (Header with Time)
- Array types (dynamic Vec and fixed-size arrays)
- Trait implementations (Clone, Debug, PartialEq)
- All primitive type mappings

## Configuration

Edit `src/main.rs` to specify which ROS packages to process:

```rust
let pkg_paths = vec![
    PathBuf::from("../rcl_interfaces/builtin_interfaces"),
    PathBuf::from("../common_interfaces/std_msgs"),
    PathBuf::from("../common_interfaces/geometry_msgs"),
    // Add more packages here...
];
```

## Example Output

### Input: ROS Message Definition

```
# geometry_msgs/Point.msg
float64 x
float64 y
float64 z
```

### Output: Rust Struct

```rust
pub mod geometry_msgs {
    pub mod msg {
        /// ROS message: geometry_msgs/Point
        #[derive(Clone, Debug, PartialEq)]
        pub struct Point {
            pub x: f64,
            pub y: f64,
            pub z: f64,
        }
        
        /// ROS message: geometry_msgs/Pose
        #[derive(Clone, Debug, PartialEq)]
        pub struct Pose {
            pub position: crate::geometry_msgs::msg::Point,
            pub orientation: crate::geometry_msgs::msg::Quaternion,
        }
    }
}
```

Note the `crate::` prefix for cross-package references - this ensures the generated code works when included in other modules or tests.

## Type Mapping

| ROS Type | Rust Type |
|----------|-----------|
| `int8`, `byte` | `i8` |
| `uint8`, `char` | `u8` |
| `int16` | `i16` |
| `uint16` | `u16` |
| `int32` | `i32` |
| `uint32` | `u32` |
| `int64` | `i64` |
| `uint64` | `u64` |
| `float32` | `f32` |
| `float64` | `f64` |
| `bool` | `bool` |
| `string` | `::std::string::String` |
| `time` | `Time` |
| `duration` | `Duration` |
| Dynamic array (`[]`) | `Vec<T>` |
| Fixed array (`[N]`) | `[T; N]` |

## Generated Packages

The tool currently generates structs for:

- **builtin_interfaces** (2 messages): Time, Duration
- **geometry_msgs** (31 messages): Point, Pose, Transform, Twist, Quaternion, etc.
- **std_msgs** (30 messages): Bool, String, Header, Int32, Float64, etc.

## Dependencies

- `roslibrust_codegen` - Parses ROS message files and resolves dependencies
- `serde` - Used in generated code (optional, for serialization support)

## How It Works

1. **Parse**: Uses `roslibrust_codegen` to find and parse `.msg` files
2. **Resolve**: Resolves dependency graph to ensure types are defined in correct order
3. **Generate**: Creates Rust structs with:
   - Proper module hierarchy (`package::msg::MessageName`)
   - Correct type mapping (ROS types → Rust types)
   - Cross-package references (e.g., `std_msgs::msg::Header`)
   - Field name escaping for Rust keywords
4. **Write**: Outputs formatted Rust code to `generated_ros_msgs.rs`

## License

This project uses components from the ROS ecosystem and various Rust crates. See individual package licenses for details.

