// Auto-generated ROS message definitions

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

pub mod builtin_interfaces {
    pub mod msg {
        // Package: builtin_interfaces

        /// ROS message: builtin_interfaces/Duration
        #[derive(Clone, Debug, PartialEq)]
        pub struct Duration {
            pub sec: i32,
            pub nanosec: u32,
        }

        /// ROS message: builtin_interfaces/Time
        #[derive(Clone, Debug, PartialEq)]
        pub struct Time {
            pub sec: i32,
            pub nanosec: u32,
        }
    }
}

pub mod geometry_msgs {
    pub mod msg {
        // Package: geometry_msgs

        /// ROS message: geometry_msgs/Accel
        #[derive(Clone, Debug, PartialEq)]
        pub struct Accel {
            pub linear: crate::geometry_msgs::msg::Vector3,
            pub angular: crate::geometry_msgs::msg::Vector3,
        }

        /// ROS message: geometry_msgs/AccelStamped
        #[derive(Clone, Debug, PartialEq)]
        pub struct AccelStamped {
            pub header: crate::std_msgs::msg::Header,
            pub accel: crate::geometry_msgs::msg::Accel,
        }

        /// ROS message: geometry_msgs/AccelWithCovariance
        #[derive(Clone, Debug, PartialEq)]
        pub struct AccelWithCovariance {
            pub accel: crate::geometry_msgs::msg::Accel,
            pub covariance: [f64; 36],
        }

        /// ROS message: geometry_msgs/AccelWithCovarianceStamped
        #[derive(Clone, Debug, PartialEq)]
        pub struct AccelWithCovarianceStamped {
            pub header: crate::std_msgs::msg::Header,
            pub accel: crate::geometry_msgs::msg::AccelWithCovariance,
        }

        /// ROS message: geometry_msgs/Inertia
        #[derive(Clone, Debug, PartialEq)]
        pub struct Inertia {
            pub m: f64,
            pub com: crate::geometry_msgs::msg::Vector3,
            pub ixx: f64,
            pub ixy: f64,
            pub ixz: f64,
            pub iyy: f64,
            pub iyz: f64,
            pub izz: f64,
        }

        /// ROS message: geometry_msgs/InertiaStamped
        #[derive(Clone, Debug, PartialEq)]
        pub struct InertiaStamped {
            pub header: crate::std_msgs::msg::Header,
            pub inertia: crate::geometry_msgs::msg::Inertia,
        }

        /// ROS message: geometry_msgs/Point
        #[derive(Clone, Debug, PartialEq)]
        pub struct Point {
            pub x: f64,
            pub y: f64,
            pub z: f64,
        }

        /// ROS message: geometry_msgs/Point32
        #[derive(Clone, Debug, PartialEq)]
        pub struct Point32 {
            pub x: f32,
            pub y: f32,
            pub z: f32,
        }

        /// ROS message: geometry_msgs/PointStamped
        #[derive(Clone, Debug, PartialEq)]
        pub struct PointStamped {
            pub header: crate::std_msgs::msg::Header,
            pub point: crate::geometry_msgs::msg::Point,
        }

        /// ROS message: geometry_msgs/Polygon
        #[derive(Clone, Debug, PartialEq)]
        pub struct Polygon {
            pub points: Vec<crate::geometry_msgs::msg::Point32>,
        }

        /// ROS message: geometry_msgs/PolygonInstance
        #[derive(Clone, Debug, PartialEq)]
        pub struct PolygonInstance {
            pub polygon: crate::geometry_msgs::msg::Polygon,
            pub id: i64,
        }

        /// ROS message: geometry_msgs/PolygonInstanceStamped
        #[derive(Clone, Debug, PartialEq)]
        pub struct PolygonInstanceStamped {
            pub header: crate::std_msgs::msg::Header,
            pub polygon: crate::geometry_msgs::msg::PolygonInstance,
        }

        /// ROS message: geometry_msgs/PolygonStamped
        #[derive(Clone, Debug, PartialEq)]
        pub struct PolygonStamped {
            pub header: crate::std_msgs::msg::Header,
            pub polygon: crate::geometry_msgs::msg::Polygon,
        }

        /// ROS message: geometry_msgs/Pose
        #[derive(Clone, Debug, PartialEq)]
        pub struct Pose {
            pub position: crate::geometry_msgs::msg::Point,
            pub orientation: crate::geometry_msgs::msg::Quaternion,
        }

        /// ROS message: geometry_msgs/PoseArray
        #[derive(Clone, Debug, PartialEq)]
        pub struct PoseArray {
            pub header: crate::std_msgs::msg::Header,
            pub poses: Vec<crate::geometry_msgs::msg::Pose>,
        }

        /// ROS message: geometry_msgs/PoseStamped
        #[derive(Clone, Debug, PartialEq)]
        pub struct PoseStamped {
            pub header: crate::std_msgs::msg::Header,
            pub pose: crate::geometry_msgs::msg::Pose,
        }

        /// ROS message: geometry_msgs/PoseWithCovariance
        #[derive(Clone, Debug, PartialEq)]
        pub struct PoseWithCovariance {
            pub pose: crate::geometry_msgs::msg::Pose,
            pub covariance: [f64; 36],
        }

        /// ROS message: geometry_msgs/PoseWithCovarianceStamped
        #[derive(Clone, Debug, PartialEq)]
        pub struct PoseWithCovarianceStamped {
            pub header: crate::std_msgs::msg::Header,
            pub pose: crate::geometry_msgs::msg::PoseWithCovariance,
        }

        /// ROS message: geometry_msgs/Quaternion
        #[derive(Clone, Debug, PartialEq)]
        pub struct Quaternion {
            pub x: f64,
            pub y: f64,
            pub z: f64,
            pub w: f64,
        }

        /// ROS message: geometry_msgs/QuaternionStamped
        #[derive(Clone, Debug, PartialEq)]
        pub struct QuaternionStamped {
            pub header: crate::std_msgs::msg::Header,
            pub quaternion: crate::geometry_msgs::msg::Quaternion,
        }

        /// ROS message: geometry_msgs/Transform
        #[derive(Clone, Debug, PartialEq)]
        pub struct Transform {
            pub translation: crate::geometry_msgs::msg::Vector3,
            pub rotation: crate::geometry_msgs::msg::Quaternion,
        }

        /// ROS message: geometry_msgs/TransformStamped
        #[derive(Clone, Debug, PartialEq)]
        pub struct TransformStamped {
            pub header: crate::std_msgs::msg::Header,
            pub child_frame_id: ::std::string::String,
            pub transform: crate::geometry_msgs::msg::Transform,
        }

        /// ROS message: geometry_msgs/Twist
        #[derive(Clone, Debug, PartialEq)]
        pub struct Twist {
            pub linear: crate::geometry_msgs::msg::Vector3,
            pub angular: crate::geometry_msgs::msg::Vector3,
        }

        /// ROS message: geometry_msgs/TwistStamped
        #[derive(Clone, Debug, PartialEq)]
        pub struct TwistStamped {
            pub header: crate::std_msgs::msg::Header,
            pub twist: crate::geometry_msgs::msg::Twist,
        }

        /// ROS message: geometry_msgs/TwistWithCovariance
        #[derive(Clone, Debug, PartialEq)]
        pub struct TwistWithCovariance {
            pub twist: crate::geometry_msgs::msg::Twist,
            pub covariance: [f64; 36],
        }

        /// ROS message: geometry_msgs/TwistWithCovarianceStamped
        #[derive(Clone, Debug, PartialEq)]
        pub struct TwistWithCovarianceStamped {
            pub header: crate::std_msgs::msg::Header,
            pub twist: crate::geometry_msgs::msg::TwistWithCovariance,
        }

        /// ROS message: geometry_msgs/Vector3
        #[derive(Clone, Debug, PartialEq)]
        pub struct Vector3 {
            pub x: f64,
            pub y: f64,
            pub z: f64,
        }

        /// ROS message: geometry_msgs/Vector3Stamped
        #[derive(Clone, Debug, PartialEq)]
        pub struct Vector3Stamped {
            pub header: crate::std_msgs::msg::Header,
            pub vector: crate::geometry_msgs::msg::Vector3,
        }

        /// ROS message: geometry_msgs/VelocityStamped
        #[derive(Clone, Debug, PartialEq)]
        pub struct VelocityStamped {
            pub header: crate::std_msgs::msg::Header,
            pub body_frame_id: ::std::string::String,
            pub reference_frame_id: ::std::string::String,
            pub velocity: crate::geometry_msgs::msg::Twist,
        }

        /// ROS message: geometry_msgs/Wrench
        #[derive(Clone, Debug, PartialEq)]
        pub struct Wrench {
            pub force: crate::geometry_msgs::msg::Vector3,
            pub torque: crate::geometry_msgs::msg::Vector3,
        }

        /// ROS message: geometry_msgs/WrenchStamped
        #[derive(Clone, Debug, PartialEq)]
        pub struct WrenchStamped {
            pub header: crate::std_msgs::msg::Header,
            pub wrench: crate::geometry_msgs::msg::Wrench,
        }
    }
}

pub mod nav_msgs {
    pub mod msg {
        // Package: nav_msgs

        /// ROS message: nav_msgs/Goals
        #[derive(Clone, Debug, PartialEq)]
        pub struct Goals {
            pub header: crate::std_msgs::msg::Header,
            pub goals: Vec<crate::geometry_msgs::msg::PoseStamped>,
        }

        /// ROS message: nav_msgs/GridCells
        #[derive(Clone, Debug, PartialEq)]
        pub struct GridCells {
            pub header: crate::std_msgs::msg::Header,
            pub cell_width: f32,
            pub cell_height: f32,
            pub cells: Vec<crate::geometry_msgs::msg::Point>,
        }

        /// ROS message: nav_msgs/MapMetaData
        #[derive(Clone, Debug, PartialEq)]
        pub struct MapMetaData {
            pub map_load_time: crate::builtin_interfaces::msg::Time,
            pub resolution: f32,
            pub width: u32,
            pub height: u32,
            pub origin: crate::geometry_msgs::msg::Pose,
        }

        /// ROS message: nav_msgs/OccupancyGrid
        #[derive(Clone, Debug, PartialEq)]
        pub struct OccupancyGrid {
            pub header: crate::std_msgs::msg::Header,
            pub info: crate::nav_msgs::msg::MapMetaData,
            pub data: Vec<i8>,
        }

        /// ROS message: nav_msgs/Odometry
        #[derive(Clone, Debug, PartialEq)]
        pub struct Odometry {
            pub header: crate::std_msgs::msg::Header,
            pub child_frame_id: ::std::string::String,
            pub pose: crate::geometry_msgs::msg::PoseWithCovariance,
            pub twist: crate::geometry_msgs::msg::TwistWithCovariance,
        }

        /// ROS message: nav_msgs/Path
        #[derive(Clone, Debug, PartialEq)]
        pub struct Path {
            pub header: crate::std_msgs::msg::Header,
            pub poses: Vec<crate::geometry_msgs::msg::PoseStamped>,
        }

        /// ROS message: nav_msgs/Trajectory
        #[derive(Clone, Debug, PartialEq)]
        pub struct Trajectory {
            pub header: crate::std_msgs::msg::Header,
            pub points: Vec<crate::nav_msgs::msg::TrajectoryPoint>,
        }

        /// ROS message: nav_msgs/TrajectoryPoint
        #[derive(Clone, Debug, PartialEq)]
        pub struct TrajectoryPoint {
            pub header: crate::std_msgs::msg::Header,
            pub pose: crate::geometry_msgs::msg::Pose,
            pub velocity: crate::geometry_msgs::msg::Twist,
            pub acceleration: crate::geometry_msgs::msg::Accel,
            pub effort: crate::geometry_msgs::msg::Wrench,
        }
    }
}

pub mod sensor_msgs {
    pub mod msg {
        // Package: sensor_msgs

        /// ROS message: sensor_msgs/BatteryState
        #[derive(Clone, Debug, PartialEq)]
        pub struct BatteryState {
            pub header: crate::std_msgs::msg::Header,
            pub voltage: f32,
            pub temperature: f32,
            pub current: f32,
            pub charge: f32,
            pub capacity: f32,
            pub design_capacity: f32,
            pub percentage: f32,
            pub power_supply_status: u8,
            pub power_supply_health: u8,
            pub power_supply_technology: u8,
            pub present: bool,
            pub cell_voltage: Vec<f32>,
            pub cell_temperature: Vec<f32>,
            pub location: ::std::string::String,
            pub serial_number: ::std::string::String,
        }

        impl BatteryState {
            pub const POWER_SUPPLY_STATUS_UNKNOWN: u8 = 0;
            pub const POWER_SUPPLY_STATUS_CHARGING: u8 = 1;
            pub const POWER_SUPPLY_STATUS_DISCHARGING: u8 = 2;
            pub const POWER_SUPPLY_STATUS_NOT_CHARGING: u8 = 3;
            pub const POWER_SUPPLY_STATUS_FULL: u8 = 4;
            pub const POWER_SUPPLY_HEALTH_UNKNOWN: u8 = 0;
            pub const POWER_SUPPLY_HEALTH_GOOD: u8 = 1;
            pub const POWER_SUPPLY_HEALTH_OVERHEAT: u8 = 2;
            pub const POWER_SUPPLY_HEALTH_DEAD: u8 = 3;
            pub const POWER_SUPPLY_HEALTH_OVERVOLTAGE: u8 = 4;
            pub const POWER_SUPPLY_HEALTH_UNSPEC_FAILURE: u8 = 5;
            pub const POWER_SUPPLY_HEALTH_COLD: u8 = 6;
            pub const POWER_SUPPLY_HEALTH_WATCHDOG_TIMER_EXPIRE: u8 = 7;
            pub const POWER_SUPPLY_HEALTH_SAFETY_TIMER_EXPIRE: u8 = 8;
            pub const POWER_SUPPLY_TECHNOLOGY_UNKNOWN: u8 = 0;
            pub const POWER_SUPPLY_TECHNOLOGY_NIMH: u8 = 1;
            pub const POWER_SUPPLY_TECHNOLOGY_LION: u8 = 2;
            pub const POWER_SUPPLY_TECHNOLOGY_LIPO: u8 = 3;
            pub const POWER_SUPPLY_TECHNOLOGY_LIFE: u8 = 4;
            pub const POWER_SUPPLY_TECHNOLOGY_NICD: u8 = 5;
            pub const POWER_SUPPLY_TECHNOLOGY_LIMN: u8 = 6;
            pub const POWER_SUPPLY_TECHNOLOGY_TERNARY: u8 = 7;
            pub const POWER_SUPPLY_TECHNOLOGY_VRLA: u8 = 8;
        }

        /// ROS message: sensor_msgs/CameraInfo
        #[derive(Clone, Debug, PartialEq)]
        pub struct CameraInfo {
            pub header: crate::std_msgs::msg::Header,
            pub height: u32,
            pub width: u32,
            pub distortion_model: ::std::string::String,
            pub d: Vec<f64>,
            pub k: [f64; 9],
            pub r: [f64; 9],
            pub p: [f64; 12],
            pub binning_x: u32,
            pub binning_y: u32,
            pub roi: crate::sensor_msgs::msg::RegionOfInterest,
        }

        /// ROS message: sensor_msgs/ChannelFloat32
        #[derive(Clone, Debug, PartialEq)]
        pub struct ChannelFloat32 {
            pub name: ::std::string::String,
            pub values: Vec<f32>,
        }

        /// ROS message: sensor_msgs/CompressedImage
        #[derive(Clone, Debug, PartialEq)]
        pub struct CompressedImage {
            pub header: crate::std_msgs::msg::Header,
            pub format: ::std::string::String,
            pub data: Vec<u8>,
        }

        /// ROS message: sensor_msgs/FluidPressure
        #[derive(Clone, Debug, PartialEq)]
        pub struct FluidPressure {
            pub header: crate::std_msgs::msg::Header,
            pub fluid_pressure: f64,
            pub variance: f64,
        }

        /// ROS message: sensor_msgs/Illuminance
        #[derive(Clone, Debug, PartialEq)]
        pub struct Illuminance {
            pub header: crate::std_msgs::msg::Header,
            pub illuminance: f64,
            pub variance: f64,
        }

        /// ROS message: sensor_msgs/Image
        #[derive(Clone, Debug, PartialEq)]
        pub struct Image {
            pub header: crate::std_msgs::msg::Header,
            pub height: u32,
            pub width: u32,
            pub encoding: ::std::string::String,
            pub is_bigendian: u8,
            pub step: u32,
            pub data: Vec<u8>,
        }

        /// ROS message: sensor_msgs/Imu
        #[derive(Clone, Debug, PartialEq)]
        pub struct Imu {
            pub header: crate::std_msgs::msg::Header,
            pub orientation: crate::geometry_msgs::msg::Quaternion,
            pub orientation_covariance: [f64; 9],
            pub angular_velocity: crate::geometry_msgs::msg::Vector3,
            pub angular_velocity_covariance: [f64; 9],
            pub linear_acceleration: crate::geometry_msgs::msg::Vector3,
            pub linear_acceleration_covariance: [f64; 9],
        }

        /// ROS message: sensor_msgs/JointState
        #[derive(Clone, Debug, PartialEq)]
        pub struct JointState {
            pub header: crate::std_msgs::msg::Header,
            pub name: Vec<::std::string::String>,
            pub position: Vec<f64>,
            pub velocity: Vec<f64>,
            pub effort: Vec<f64>,
        }

        /// ROS message: sensor_msgs/Joy
        #[derive(Clone, Debug, PartialEq)]
        pub struct Joy {
            pub header: crate::std_msgs::msg::Header,
            pub axes: Vec<f32>,
            pub buttons: Vec<i32>,
        }

        /// ROS message: sensor_msgs/JoyFeedback
        #[derive(Clone, Debug, PartialEq)]
        pub struct JoyFeedback {
            pub r#type: u8,
            pub id: u8,
            pub intensity: f32,
        }

        impl JoyFeedback {
            pub const TYPE_LED: u8 = 0;
            pub const TYPE_RUMBLE: u8 = 1;
            pub const TYPE_BUZZER: u8 = 2;
        }

        /// ROS message: sensor_msgs/JoyFeedbackArray
        #[derive(Clone, Debug, PartialEq)]
        pub struct JoyFeedbackArray {
            pub array: Vec<crate::sensor_msgs::msg::JoyFeedback>,
        }

        /// ROS message: sensor_msgs/LaserEcho
        #[derive(Clone, Debug, PartialEq)]
        pub struct LaserEcho {
            pub echoes: Vec<f32>,
        }

        /// ROS message: sensor_msgs/LaserScan
        #[derive(Clone, Debug, PartialEq)]
        pub struct LaserScan {
            pub header: crate::std_msgs::msg::Header,
            pub angle_min: f32,
            pub angle_max: f32,
            pub angle_increment: f32,
            pub time_increment: f32,
            pub scan_time: f32,
            pub range_min: f32,
            pub range_max: f32,
            pub ranges: Vec<f32>,
            pub intensities: Vec<f32>,
        }

        /// ROS message: sensor_msgs/MagneticField
        #[derive(Clone, Debug, PartialEq)]
        pub struct MagneticField {
            pub header: crate::std_msgs::msg::Header,
            pub magnetic_field: crate::geometry_msgs::msg::Vector3,
            pub magnetic_field_covariance: [f64; 9],
        }

        /// ROS message: sensor_msgs/MultiDOFJointState
        #[derive(Clone, Debug, PartialEq)]
        pub struct MultiDOFJointState {
            pub header: crate::std_msgs::msg::Header,
            pub joint_names: Vec<::std::string::String>,
            pub transforms: Vec<crate::geometry_msgs::msg::Transform>,
            pub twist: Vec<crate::geometry_msgs::msg::Twist>,
            pub wrench: Vec<crate::geometry_msgs::msg::Wrench>,
        }

        /// ROS message: sensor_msgs/MultiEchoLaserScan
        #[derive(Clone, Debug, PartialEq)]
        pub struct MultiEchoLaserScan {
            pub header: crate::std_msgs::msg::Header,
            pub angle_min: f32,
            pub angle_max: f32,
            pub angle_increment: f32,
            pub time_increment: f32,
            pub scan_time: f32,
            pub range_min: f32,
            pub range_max: f32,
            pub ranges: Vec<crate::sensor_msgs::msg::LaserEcho>,
            pub intensities: Vec<crate::sensor_msgs::msg::LaserEcho>,
        }

        /// ROS message: sensor_msgs/NavSatFix
        #[derive(Clone, Debug, PartialEq)]
        pub struct NavSatFix {
            pub header: crate::std_msgs::msg::Header,
            pub status: crate::sensor_msgs::msg::NavSatStatus,
            pub latitude: f64,
            pub longitude: f64,
            pub altitude: f64,
            pub position_covariance: [f64; 9],
            pub position_covariance_type: u8,
        }

        impl NavSatFix {
            pub const COVARIANCE_TYPE_UNKNOWN: u8 = 0;
            pub const COVARIANCE_TYPE_APPROXIMATED: u8 = 1;
            pub const COVARIANCE_TYPE_DIAGONAL_KNOWN: u8 = 2;
            pub const COVARIANCE_TYPE_KNOWN: u8 = 3;
        }

        /// ROS message: sensor_msgs/NavSatStatus
        #[derive(Clone, Debug, PartialEq)]
        pub struct NavSatStatus {
            pub status: i8,
            pub service: u16,
        }

        impl NavSatStatus {
            pub const STATUS_UNKNOWN: i8 = -2;
            pub const STATUS_NO_FIX: i8 = -1;
            pub const STATUS_FIX: i8 = 0;
            pub const STATUS_SBAS_FIX: i8 = 1;
            pub const STATUS_GBAS_FIX: i8 = 2;
            pub const SERVICE_UNKNOWN: u16 = 0;
            pub const SERVICE_GPS: u16 = 1;
            pub const SERVICE_GLONASS: u16 = 2;
            pub const SERVICE_COMPASS: u16 = 4;
            pub const SERVICE_GALILEO: u16 = 8;
        }

        /// ROS message: sensor_msgs/PointCloud
        #[derive(Clone, Debug, PartialEq)]
        pub struct PointCloud {
            pub header: crate::std_msgs::msg::Header,
            pub points: Vec<crate::geometry_msgs::msg::Point32>,
            pub channels: Vec<crate::sensor_msgs::msg::ChannelFloat32>,
        }

        /// ROS message: sensor_msgs/PointCloud2
        #[derive(Clone, Debug, PartialEq)]
        pub struct PointCloud2 {
            pub header: crate::std_msgs::msg::Header,
            pub height: u32,
            pub width: u32,
            pub fields: Vec<crate::sensor_msgs::msg::PointField>,
            pub is_bigendian: bool,
            pub point_step: u32,
            pub row_step: u32,
            pub data: Vec<u8>,
            pub is_dense: bool,
        }

        /// ROS message: sensor_msgs/PointField
        #[derive(Clone, Debug, PartialEq)]
        pub struct PointField {
            pub name: ::std::string::String,
            pub offset: u32,
            pub datatype: u8,
            pub count: u32,
        }

        impl PointField {
            pub const INT8: u8 = 1;
            pub const UINT8: u8 = 2;
            pub const INT16: u8 = 3;
            pub const UINT16: u8 = 4;
            pub const INT32: u8 = 5;
            pub const UINT32: u8 = 6;
            pub const FLOAT32: u8 = 7;
            pub const FLOAT64: u8 = 8;
            pub const INT64: u8 = 9;
            pub const UINT64: u8 = 10;
            pub const BOOL: u8 = 11;
        }

        /// ROS message: sensor_msgs/Range
        #[derive(Clone, Debug, PartialEq)]
        pub struct Range {
            pub header: crate::std_msgs::msg::Header,
            pub radiation_type: u8,
            pub field_of_view: f32,
            pub min_range: f32,
            pub max_range: f32,
            pub range: f32,
            pub variance: f32,
        }

        impl Range {
            pub const ULTRASOUND: u8 = 0;
            pub const INFRARED: u8 = 1;
        }

        /// ROS message: sensor_msgs/RegionOfInterest
        #[derive(Clone, Debug, PartialEq)]
        pub struct RegionOfInterest {
            pub x_offset: u32,
            pub y_offset: u32,
            pub height: u32,
            pub width: u32,
            pub do_rectify: bool,
        }

        /// ROS message: sensor_msgs/RelativeHumidity
        #[derive(Clone, Debug, PartialEq)]
        pub struct RelativeHumidity {
            pub header: crate::std_msgs::msg::Header,
            pub relative_humidity: f64,
            pub variance: f64,
        }

        /// ROS message: sensor_msgs/Temperature
        #[derive(Clone, Debug, PartialEq)]
        pub struct Temperature {
            pub header: crate::std_msgs::msg::Header,
            pub temperature: f64,
            pub variance: f64,
        }

        /// ROS message: sensor_msgs/TimeReference
        #[derive(Clone, Debug, PartialEq)]
        pub struct TimeReference {
            pub header: crate::std_msgs::msg::Header,
            pub time_ref: crate::builtin_interfaces::msg::Time,
            pub source: ::std::string::String,
        }
    }
}

pub mod shape_msgs {
    pub mod msg {
        // Package: shape_msgs

        /// ROS message: shape_msgs/Mesh
        #[derive(Clone, Debug, PartialEq)]
        pub struct Mesh {
            pub triangles: Vec<crate::shape_msgs::msg::MeshTriangle>,
            pub vertices: Vec<crate::geometry_msgs::msg::Point>,
        }

        /// ROS message: shape_msgs/MeshTriangle
        #[derive(Clone, Debug, PartialEq)]
        pub struct MeshTriangle {
            pub vertex_indices: [u32; 3],
        }

        /// ROS message: shape_msgs/Plane
        #[derive(Clone, Debug, PartialEq)]
        pub struct Plane {
            pub coef: [f64; 4],
        }

        /// ROS message: shape_msgs/SolidPrimitive
        #[derive(Clone, Debug, PartialEq)]
        pub struct SolidPrimitive {
            pub r#type: u8,
            pub dimensions: Vec<f64>,
            pub polygon: crate::geometry_msgs::msg::Polygon,
        }

        impl SolidPrimitive {
            pub const BOX: u8 = 1;
            pub const SPHERE: u8 = 2;
            pub const CYLINDER: u8 = 3;
            pub const CONE: u8 = 4;
            pub const PRISM: u8 = 5;
            pub const BOX_X: u8 = 0;
            pub const BOX_Y: u8 = 1;
            pub const BOX_Z: u8 = 2;
            pub const SPHERE_RADIUS: u8 = 0;
            pub const CYLINDER_HEIGHT: u8 = 0;
            pub const CYLINDER_RADIUS: u8 = 1;
            pub const CONE_HEIGHT: u8 = 0;
            pub const CONE_RADIUS: u8 = 1;
            pub const PRISM_HEIGHT: u8 = 0;
        }
    }
}

pub mod std_msgs {
    pub mod msg {
        // Package: std_msgs

        /// ROS message: std_msgs/Bool
        #[derive(Clone, Debug, PartialEq)]
        pub struct Bool {
            pub data: bool,
        }

        /// ROS message: std_msgs/Byte
        #[derive(Clone, Debug, PartialEq)]
        pub struct Byte {
            pub data: i8,
        }

        /// ROS message: std_msgs/ByteMultiArray
        #[derive(Clone, Debug, PartialEq)]
        pub struct ByteMultiArray {
            pub layout: crate::std_msgs::msg::MultiArrayLayout,
            pub data: Vec<i8>,
        }

        /// ROS message: std_msgs/Char
        #[derive(Clone, Debug, PartialEq)]
        pub struct Char {
            pub data: u8,
        }

        /// ROS message: std_msgs/ColorRGBA
        #[derive(Clone, Debug, PartialEq)]
        pub struct ColorRGBA {
            pub r: f32,
            pub g: f32,
            pub b: f32,
            pub a: f32,
        }

        /// ROS message: std_msgs/Empty
        #[derive(Clone, Debug, PartialEq)]
        pub struct Empty {}

        /// ROS message: std_msgs/Float32
        #[derive(Clone, Debug, PartialEq)]
        pub struct Float32 {
            pub data: f32,
        }

        /// ROS message: std_msgs/Float32MultiArray
        #[derive(Clone, Debug, PartialEq)]
        pub struct Float32MultiArray {
            pub layout: crate::std_msgs::msg::MultiArrayLayout,
            pub data: Vec<f32>,
        }

        /// ROS message: std_msgs/Float64
        #[derive(Clone, Debug, PartialEq)]
        pub struct Float64 {
            pub data: f64,
        }

        /// ROS message: std_msgs/Float64MultiArray
        #[derive(Clone, Debug, PartialEq)]
        pub struct Float64MultiArray {
            pub layout: crate::std_msgs::msg::MultiArrayLayout,
            pub data: Vec<f64>,
        }

        /// ROS message: std_msgs/Header
        #[derive(Clone, Debug, PartialEq)]
        pub struct Header {
            pub stamp: crate::builtin_interfaces::msg::Time,
            pub frame_id: ::std::string::String,
        }

        /// ROS message: std_msgs/Int16
        #[derive(Clone, Debug, PartialEq)]
        pub struct Int16 {
            pub data: i16,
        }

        /// ROS message: std_msgs/Int16MultiArray
        #[derive(Clone, Debug, PartialEq)]
        pub struct Int16MultiArray {
            pub layout: crate::std_msgs::msg::MultiArrayLayout,
            pub data: Vec<i16>,
        }

        /// ROS message: std_msgs/Int32
        #[derive(Clone, Debug, PartialEq)]
        pub struct Int32 {
            pub data: i32,
        }

        /// ROS message: std_msgs/Int32MultiArray
        #[derive(Clone, Debug, PartialEq)]
        pub struct Int32MultiArray {
            pub layout: crate::std_msgs::msg::MultiArrayLayout,
            pub data: Vec<i32>,
        }

        /// ROS message: std_msgs/Int64
        #[derive(Clone, Debug, PartialEq)]
        pub struct Int64 {
            pub data: i64,
        }

        /// ROS message: std_msgs/Int64MultiArray
        #[derive(Clone, Debug, PartialEq)]
        pub struct Int64MultiArray {
            pub layout: crate::std_msgs::msg::MultiArrayLayout,
            pub data: Vec<i64>,
        }

        /// ROS message: std_msgs/Int8
        #[derive(Clone, Debug, PartialEq)]
        pub struct Int8 {
            pub data: i8,
        }

        /// ROS message: std_msgs/Int8MultiArray
        #[derive(Clone, Debug, PartialEq)]
        pub struct Int8MultiArray {
            pub layout: crate::std_msgs::msg::MultiArrayLayout,
            pub data: Vec<i8>,
        }

        /// ROS message: std_msgs/MultiArrayDimension
        #[derive(Clone, Debug, PartialEq)]
        pub struct MultiArrayDimension {
            pub label: ::std::string::String,
            pub size: u32,
            pub stride: u32,
        }

        /// ROS message: std_msgs/MultiArrayLayout
        #[derive(Clone, Debug, PartialEq)]
        pub struct MultiArrayLayout {
            pub dim: Vec<crate::std_msgs::msg::MultiArrayDimension>,
            pub data_offset: u32,
        }

        /// ROS message: std_msgs/String
        #[derive(Clone, Debug, PartialEq)]
        pub struct String {
            pub data: ::std::string::String,
        }

        /// ROS message: std_msgs/UInt16
        #[derive(Clone, Debug, PartialEq)]
        pub struct UInt16 {
            pub data: u16,
        }

        /// ROS message: std_msgs/UInt16MultiArray
        #[derive(Clone, Debug, PartialEq)]
        pub struct UInt16MultiArray {
            pub layout: crate::std_msgs::msg::MultiArrayLayout,
            pub data: Vec<u16>,
        }

        /// ROS message: std_msgs/UInt32
        #[derive(Clone, Debug, PartialEq)]
        pub struct UInt32 {
            pub data: u32,
        }

        /// ROS message: std_msgs/UInt32MultiArray
        #[derive(Clone, Debug, PartialEq)]
        pub struct UInt32MultiArray {
            pub layout: crate::std_msgs::msg::MultiArrayLayout,
            pub data: Vec<u32>,
        }

        /// ROS message: std_msgs/UInt64
        #[derive(Clone, Debug, PartialEq)]
        pub struct UInt64 {
            pub data: u64,
        }

        /// ROS message: std_msgs/UInt64MultiArray
        #[derive(Clone, Debug, PartialEq)]
        pub struct UInt64MultiArray {
            pub layout: crate::std_msgs::msg::MultiArrayLayout,
            pub data: Vec<u64>,
        }

        /// ROS message: std_msgs/UInt8
        #[derive(Clone, Debug, PartialEq)]
        pub struct UInt8 {
            pub data: u8,
        }

        /// ROS message: std_msgs/UInt8MultiArray
        #[derive(Clone, Debug, PartialEq)]
        pub struct UInt8MultiArray {
            pub layout: crate::std_msgs::msg::MultiArrayLayout,
            pub data: Vec<u8>,
        }
    }
}

pub mod trajectory_msgs {
    pub mod msg {
        // Package: trajectory_msgs

        /// ROS message: trajectory_msgs/JointTrajectory
        #[derive(Clone, Debug, PartialEq)]
        pub struct JointTrajectory {
            pub header: crate::std_msgs::msg::Header,
            pub joint_names: Vec<::std::string::String>,
            pub points: Vec<crate::trajectory_msgs::msg::JointTrajectoryPoint>,
        }

        /// ROS message: trajectory_msgs/JointTrajectoryPoint
        #[derive(Clone, Debug, PartialEq)]
        pub struct JointTrajectoryPoint {
            pub positions: Vec<f64>,
            pub velocities: Vec<f64>,
            pub accelerations: Vec<f64>,
            pub effort: Vec<f64>,
            pub time_from_start: crate::builtin_interfaces::msg::Duration,
        }

        /// ROS message: trajectory_msgs/MultiDOFJointTrajectory
        #[derive(Clone, Debug, PartialEq)]
        pub struct MultiDOFJointTrajectory {
            pub header: crate::std_msgs::msg::Header,
            pub joint_names: Vec<::std::string::String>,
            pub points: Vec<crate::trajectory_msgs::msg::MultiDOFJointTrajectoryPoint>,
        }

        /// ROS message: trajectory_msgs/MultiDOFJointTrajectoryPoint
        #[derive(Clone, Debug, PartialEq)]
        pub struct MultiDOFJointTrajectoryPoint {
            pub transforms: Vec<crate::geometry_msgs::msg::Transform>,
            pub velocities: Vec<crate::geometry_msgs::msg::Twist>,
            pub accelerations: Vec<crate::geometry_msgs::msg::Twist>,
            pub time_from_start: crate::builtin_interfaces::msg::Duration,
        }
    }
}
