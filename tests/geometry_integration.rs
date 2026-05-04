//! Integration tests for generated ROS geometry message structs
//!
//! This test file verifies that the generated structs from ROS messages
//! work correctly and can be used in real code.

// Include the generated code
#![allow(dead_code)]
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/generated_ros_msgs.rs"));

#[cfg(test)]
mod geometry_tests {
    use super::*;

    #[test]
    fn test_point_creation() {
        let point = geometry_msgs::msg::Point {
            x: 1.0,
            y: 2.0,
            z: 3.0,
        };

        assert_eq!(point.x, 1.0);
        assert_eq!(point.y, 2.0);
        assert_eq!(point.z, 3.0);
    }

    #[test]
    fn test_point32_creation() {
        let point = geometry_msgs::msg::Point32 {
            x: 1.0,
            y: 2.0,
            z: 3.0,
        };

        assert_eq!(point.x, 1.0f32);
        assert_eq!(point.y, 2.0f32);
        assert_eq!(point.z, 3.0f32);
    }

    #[test]
    fn test_quaternion_creation() {
        // Identity quaternion
        let quat = geometry_msgs::msg::Quaternion {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 1.0,
        };

        assert_eq!(quat.w, 1.0);
        assert_eq!(quat.x, 0.0);
        assert_eq!(quat.y, 0.0);
        assert_eq!(quat.z, 0.0);
    }

    #[test]
    fn test_pose_creation_with_nested_structs() {
        // Create a Pose using nested Point and Quaternion
        let pose = geometry_msgs::msg::Pose {
            position: geometry_msgs::msg::Point {
                x: 1.0,
                y: 2.0,
                z: 3.0,
            },
            orientation: geometry_msgs::msg::Quaternion {
                x: 0.0,
                y: 0.0,
                z: 0.0,
                w: 1.0,
            },
        };

        assert_eq!(pose.position.x, 1.0);
        assert_eq!(pose.position.y, 2.0);
        assert_eq!(pose.position.z, 3.0);
        assert_eq!(pose.orientation.w, 1.0);
    }

    #[test]
    fn test_vector3_creation() {
        let vec3 = geometry_msgs::msg::Vector3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        };

        assert_eq!(vec3.x, 1.0);
        assert_eq!(vec3.y, 0.0);
        assert_eq!(vec3.z, 0.0);
    }

    #[test]
    fn test_twist_with_nested_vector3() {
        let twist = geometry_msgs::msg::Twist {
            linear: geometry_msgs::msg::Vector3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
            angular: geometry_msgs::msg::Vector3 {
                x: 0.0,
                y: 0.0,
                z: 0.1,
            },
        };

        assert_eq!(twist.linear.x, 1.0);
        assert_eq!(twist.angular.z, 0.1);
    }

    #[test]
    fn test_transform_creation() {
        let transform = geometry_msgs::msg::Transform {
            translation: geometry_msgs::msg::Vector3 {
                x: 1.0,
                y: 2.0,
                z: 3.0,
            },
            rotation: geometry_msgs::msg::Quaternion {
                x: 0.0,
                y: 0.0,
                z: 0.0,
                w: 1.0,
            },
        };

        assert_eq!(transform.translation.x, 1.0);
        assert_eq!(transform.rotation.w, 1.0);
    }

    #[test]
    fn test_polygon_with_dynamic_array() {
        // Test Vec<Point32> (dynamic array)
        let polygon = geometry_msgs::msg::Polygon {
            points: vec![
                geometry_msgs::msg::Point32 { x: 0.0, y: 0.0, z: 0.0 },
                geometry_msgs::msg::Point32 { x: 1.0, y: 0.0, z: 0.0 },
                geometry_msgs::msg::Point32 { x: 1.0, y: 1.0, z: 0.0 },
            ],
        };

        assert_eq!(polygon.points.len(), 3);
        assert_eq!(polygon.points[1].x, 1.0);
    }

    #[test]
    fn test_pose_with_covariance_fixed_array() {
        // Test fixed-size array [f64; 36]
        let covariance = [0.0; 36];
        let pose_cov = geometry_msgs::msg::PoseWithCovariance {
            pose: geometry_msgs::msg::Pose {
                position: geometry_msgs::msg::Point { x: 0.0, y: 0.0, z: 0.0 },
                orientation: geometry_msgs::msg::Quaternion { x: 0.0, y: 0.0, z: 0.0, w: 1.0 },
            },
            covariance,
        };

        assert_eq!(pose_cov.covariance.len(), 36);
        assert_eq!(pose_cov.covariance[0], 0.0);
    }

    #[test]
    fn test_clone_trait() {
        let point = geometry_msgs::msg::Point {
            x: 1.0,
            y: 2.0,
            z: 3.0,
        };

        let cloned = point.clone();
        assert_eq!(point, cloned);
        assert_eq!(cloned.x, 1.0);
    }

    #[test]
    fn test_debug_trait() {
        let point = geometry_msgs::msg::Point {
            x: 1.0,
            y: 2.0,
            z: 3.0,
        };

        let debug_str = format!("{:?}", point);
        assert!(debug_str.contains("Point"));
        assert!(debug_str.contains("1.0"));
    }

    #[test]
    fn test_equality() {
        let point1 = geometry_msgs::msg::Point {
            x: 1.0,
            y: 2.0,
            z: 3.0,
        };

        let point2 = geometry_msgs::msg::Point {
            x: 1.0,
            y: 2.0,
            z: 3.0,
        };

        let point3 = geometry_msgs::msg::Point {
            x: 1.0,
            y: 2.0,
            z: 4.0,
        };

        assert_eq!(point1, point2);
        assert_ne!(point1, point3);
    }

    #[test]
    fn test_wrench_creation() {
        let wrench = geometry_msgs::msg::Wrench {
            force: geometry_msgs::msg::Vector3 {
                x: 10.0,
                y: 0.0,
                z: 0.0,
            },
            torque: geometry_msgs::msg::Vector3 {
                x: 0.0,
                y: 0.0,
                z: 5.0,
            },
        };

        assert_eq!(wrench.force.x, 10.0);
        assert_eq!(wrench.torque.z, 5.0);
    }

    #[test]
    fn test_accel_creation() {
        let accel = geometry_msgs::msg::Accel {
            linear: geometry_msgs::msg::Vector3 {
                x: 1.0,
                y: 0.0,
                z: -9.81,
            },
            angular: geometry_msgs::msg::Vector3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
        };

        assert_eq!(accel.linear.z, -9.81);
    }

    #[test]
    fn test_inertia_creation() {
        let inertia = geometry_msgs::msg::Inertia {
            m: 1.0,
            com: geometry_msgs::msg::Vector3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            ixx: 1.0,
            ixy: 0.0,
            ixz: 0.0,
            iyy: 1.0,
            iyz: 0.0,
            izz: 1.0,
        };

        assert_eq!(inertia.m, 1.0);
        assert_eq!(inertia.ixx, 1.0);
        assert_eq!(inertia.iyy, 1.0);
        assert_eq!(inertia.izz, 1.0);
    }
}

#[cfg(test)]
mod cross_package_tests {
    use super::*;

    #[test]
    fn test_header_with_builtin_time() {
        // Test cross-package reference: Header uses builtin_interfaces::Time
        let header = std_msgs::msg::Header {
            stamp: builtin_interfaces::msg::Time {
                sec: 1234,
                nanosec: 5678,
            },
            frame_id: "world".to_string(),
        };

        assert_eq!(header.stamp.sec, 1234);
        assert_eq!(header.stamp.nanosec, 5678);
        assert_eq!(header.frame_id, "world");
    }

    #[test]
    fn test_pose_stamped_cross_package() {
        // PoseStamped uses both std_msgs::Header and geometry_msgs types
        let pose_stamped = geometry_msgs::msg::PoseStamped {
            header: std_msgs::msg::Header {
                stamp: builtin_interfaces::msg::Time {
                    sec: 100,
                    nanosec: 200,
                },
                frame_id: "base_link".to_string(),
            },
            pose: geometry_msgs::msg::Pose {
                position: geometry_msgs::msg::Point {
                    x: 1.0,
                    y: 2.0,
                    z: 3.0,
                },
                orientation: geometry_msgs::msg::Quaternion {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                    w: 1.0,
                },
            },
        };

        assert_eq!(pose_stamped.header.frame_id, "base_link");
        assert_eq!(pose_stamped.pose.position.x, 1.0);
        assert_eq!(pose_stamped.header.stamp.sec, 100);
    }

    #[test]
    fn test_transform_stamped() {
        let transform_stamped = geometry_msgs::msg::TransformStamped {
            header: std_msgs::msg::Header {
                stamp: builtin_interfaces::msg::Time {
                    sec: 0,
                    nanosec: 0,
                },
                frame_id: "map".to_string(),
            },
            child_frame_id: "base_link".to_string(),
            transform: geometry_msgs::msg::Transform {
                translation: geometry_msgs::msg::Vector3 {
                    x: 1.0,
                    y: 2.0,
                    z: 0.0,
                },
                rotation: geometry_msgs::msg::Quaternion {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                    w: 1.0,
                },
            },
        };

        assert_eq!(transform_stamped.header.frame_id, "map");
        assert_eq!(transform_stamped.child_frame_id, "base_link");
        assert_eq!(transform_stamped.transform.translation.x, 1.0);
    }

    #[test]
    fn test_twist_stamped() {
        let twist_stamped = geometry_msgs::msg::TwistStamped {
            header: std_msgs::msg::Header {
                stamp: builtin_interfaces::msg::Time {
                    sec: 42,
                    nanosec: 1000,
                },
                frame_id: "odom".to_string(),
            },
            twist: geometry_msgs::msg::Twist {
                linear: geometry_msgs::msg::Vector3 {
                    x: 0.5,
                    y: 0.0,
                    z: 0.0,
                },
                angular: geometry_msgs::msg::Vector3 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.1,
                },
            },
        };

        assert_eq!(twist_stamped.header.frame_id, "odom");
        assert_eq!(twist_stamped.twist.linear.x, 0.5);
        assert_eq!(twist_stamped.twist.angular.z, 0.1);
    }
}

#[cfg(test)]
mod std_msgs_tests {
    use super::*;

    #[test]
    fn test_bool_message() {
        let msg = std_msgs::msg::Bool { data: true };
        assert_eq!(msg.data, true);
    }

    #[test]
    fn test_string_message() {
        let msg = std_msgs::msg::String {
            data: "Hello, ROS!".to_string(),
        };
        assert_eq!(msg.data, "Hello, ROS!");
    }

    #[test]
    fn test_int_messages() {
        let int32_msg = std_msgs::msg::Int32 { data: -42 };
        let uint32_msg = std_msgs::msg::UInt32 { data: 42 };

        assert_eq!(int32_msg.data, -42);
        assert_eq!(uint32_msg.data, 42);
    }

    #[test]
    fn test_float_messages() {
        let float32_msg = std_msgs::msg::Float32 { data: 3.14 };
        let float64_msg = std_msgs::msg::Float64 { data: 2.71828 };

        assert!((float32_msg.data - 3.14).abs() < 0.001);
        assert!((float64_msg.data - 2.71828).abs() < 0.00001);
    }

    #[test]
    fn test_empty_message() {
        let _msg = std_msgs::msg::Empty {};
        // Empty struct has no fields, just verify it compiles
    }

    #[test]
    fn test_color_rgba() {
        let color = std_msgs::msg::ColorRGBA {
            r: 1.0,
            g: 0.5,
            b: 0.0,
            a: 1.0,
        };

        assert_eq!(color.r, 1.0);
        assert_eq!(color.g, 0.5);
        assert_eq!(color.b, 0.0);
        assert_eq!(color.a, 1.0);
    }
}

#[cfg(test)]
mod builtin_interfaces_tests {
    use super::*;

    #[test]
    fn test_time_creation() {
        let time = builtin_interfaces::msg::Time {
            sec: 1234567890,
            nanosec: 123456789,
        };

        assert_eq!(time.sec, 1234567890);
        assert_eq!(time.nanosec, 123456789);
    }

    #[test]
    fn test_duration_creation() {
        let duration = builtin_interfaces::msg::Duration {
            sec: 10,
            nanosec: 500000000,
        };

        assert_eq!(duration.sec, 10);
        assert_eq!(duration.nanosec, 500000000);
    }

    #[test]
    fn test_negative_duration() {
        let duration = builtin_interfaces::msg::Duration {
            sec: -5,
            nanosec: 0,
        };

        assert_eq!(duration.sec, -5);
    }
}

#[cfg(test)]
mod nav_msgs_tests {
    use super::*;

    #[test]
    fn test_odometry_creation() {
        // Test Odometry - commonly used for robot localization
        let odom = nav_msgs::msg::Odometry {
            header: std_msgs::msg::Header {
                stamp: builtin_interfaces::msg::Time {
                    sec: 100,
                    nanosec: 0,
                },
                frame_id: "odom".to_string(),
            },
            child_frame_id: "base_link".to_string(),
            pose: geometry_msgs::msg::PoseWithCovariance {
                pose: geometry_msgs::msg::Pose {
                    position: geometry_msgs::msg::Point {
                        x: 1.0,
                        y: 2.0,
                        z: 0.0,
                    },
                    orientation: geometry_msgs::msg::Quaternion {
                        x: 0.0,
                        y: 0.0,
                        z: 0.0,
                        w: 1.0,
                    },
                },
                covariance: [0.0; 36],
            },
            twist: geometry_msgs::msg::TwistWithCovariance {
                twist: geometry_msgs::msg::Twist {
                    linear: geometry_msgs::msg::Vector3 {
                        x: 0.5,
                        y: 0.0,
                        z: 0.0,
                    },
                    angular: geometry_msgs::msg::Vector3 {
                        x: 0.0,
                        y: 0.0,
                        z: 0.1,
                    },
                },
                covariance: [0.0; 36],
            },
        };

        assert_eq!(odom.header.frame_id, "odom");
        assert_eq!(odom.child_frame_id, "base_link");
        assert_eq!(odom.pose.pose.position.x, 1.0);
        assert_eq!(odom.twist.twist.linear.x, 0.5);
    }
}

#[cfg(test)]
mod shape_msgs_tests {
    use super::*;

    #[test]
    fn test_plane_creation() {
        // Test Plane - represents a plane equation ax + by + cz + d = 0
        let plane = shape_msgs::msg::Plane {
            coef: [1.0, 0.0, 0.0, -5.0], // x = 5 plane
        };

        assert_eq!(plane.coef.len(), 4);
        assert_eq!(plane.coef[0], 1.0);
        assert_eq!(plane.coef[3], -5.0);
    }
}

#[cfg(test)]
mod trajectory_msgs_tests {
    use super::*;

    #[test]
    fn test_joint_trajectory_point_creation() {
        // Test JointTrajectoryPoint - represents a point in a joint trajectory
        let point = trajectory_msgs::msg::JointTrajectoryPoint {
            positions: vec![0.0, 1.57, -1.57], // 3 joint positions
            velocities: vec![0.1, 0.2, 0.3],
            accelerations: vec![0.01, 0.02, 0.03],
            effort: vec![1.0, 2.0, 3.0],
            time_from_start: builtin_interfaces::msg::Duration {
                sec: 2,
                nanosec: 500000000,
            },
        };

        assert_eq!(point.positions.len(), 3);
        assert_eq!(point.positions[1], 1.57);
        assert_eq!(point.velocities[0], 0.1);
        assert_eq!(point.time_from_start.sec, 2);
    }
}

#[cfg(test)]
mod sensor_msgs_tests {
    use super::*;

    #[test]
    fn test_laser_scan_creation() {
        // Test LaserScan - commonly used for 2D LIDAR data
        let scan = sensor_msgs::msg::LaserScan {
            header: std_msgs::msg::Header {
                stamp: builtin_interfaces::msg::Time {
                    sec: 100,
                    nanosec: 0,
                },
                frame_id: "laser".to_string(),
            },
            angle_min: -1.57, // -90 degrees
            angle_max: 1.57,  // +90 degrees
            angle_increment: 0.01,
            time_increment: 0.0001,
            scan_time: 0.1,
            range_min: 0.1,
            range_max: 30.0,
            ranges: vec![1.0, 2.0, 3.0, 4.0, 5.0],
            intensities: vec![100.0, 200.0, 150.0, 180.0, 220.0],
        };

        assert_eq!(scan.header.frame_id, "laser");
        assert_eq!(scan.angle_min, -1.57);
        assert_eq!(scan.angle_max, 1.57);
        assert_eq!(scan.ranges.len(), 5);
        assert_eq!(scan.ranges[2], 3.0);
        assert_eq!(scan.intensities.len(), 5);
    }

    #[test]
    fn test_battery_state_constants() {
        // Test that BatteryState constants are accessible and have correct values
        assert_eq!(sensor_msgs::msg::BatteryState::POWER_SUPPLY_STATUS_UNKNOWN, 0);
        assert_eq!(sensor_msgs::msg::BatteryState::POWER_SUPPLY_STATUS_CHARGING, 1);
        assert_eq!(sensor_msgs::msg::BatteryState::POWER_SUPPLY_STATUS_DISCHARGING, 2);
        assert_eq!(sensor_msgs::msg::BatteryState::POWER_SUPPLY_STATUS_NOT_CHARGING, 3);
        assert_eq!(sensor_msgs::msg::BatteryState::POWER_SUPPLY_STATUS_FULL, 4);

        // Test using a constant with a BatteryState struct
        let battery = sensor_msgs::msg::BatteryState {
            header: std_msgs::msg::Header {
                stamp: builtin_interfaces::msg::Time { sec: 0, nanosec: 0 },
                frame_id: "battery".to_string(),
            },
            voltage: 12.5,
            temperature: 25.0,
            current: 1.5,
            charge: 50.0,
            capacity: 100.0,
            design_capacity: 100.0,
            percentage: 50.0,
            power_supply_status: sensor_msgs::msg::BatteryState::POWER_SUPPLY_STATUS_CHARGING,
            power_supply_health: sensor_msgs::msg::BatteryState::POWER_SUPPLY_HEALTH_GOOD,
            power_supply_technology: sensor_msgs::msg::BatteryState::POWER_SUPPLY_TECHNOLOGY_LION,
            present: true,
            cell_voltage: vec![4.2, 4.15, 4.18],
            cell_temperature: vec![25.0, 24.5, 25.2],
            location: "main".to_string(),
            serial_number: "BAT001".to_string(),
        };

        assert_eq!(battery.power_supply_status, 1); // CHARGING
        assert_eq!(battery.voltage, 12.5);
    }
}

#[cfg(test)]
mod constants_tests {
    use super::*;

    #[test]
    fn test_shape_msgs_solid_primitive_constants() {
        // Test that shape constants are accessible
        assert_eq!(shape_msgs::msg::SolidPrimitive::BOX, 1);
        assert_eq!(shape_msgs::msg::SolidPrimitive::SPHERE, 2);
        assert_eq!(shape_msgs::msg::SolidPrimitive::CYLINDER, 3);
        assert_eq!(shape_msgs::msg::SolidPrimitive::CONE, 4);
        
        // Test dimension index constants
        assert_eq!(shape_msgs::msg::SolidPrimitive::BOX_X, 0);
        assert_eq!(shape_msgs::msg::SolidPrimitive::BOX_Y, 1);
        assert_eq!(shape_msgs::msg::SolidPrimitive::BOX_Z, 2);
        
        // Test using constant with struct
        let box_shape = shape_msgs::msg::SolidPrimitive {
            r#type: shape_msgs::msg::SolidPrimitive::BOX,
            dimensions: vec![1.0, 2.0, 3.0], // x, y, z dimensions
            polygon: geometry_msgs::msg::Polygon {
                points: vec![],
            },
        };
        
        assert_eq!(box_shape.r#type, 1); // BOX type
    }

    #[test]
    fn test_sensor_msgs_point_field_constants() {
        // Test PointField datatype constants
        assert_eq!(sensor_msgs::msg::PointField::INT8, 1);
        assert_eq!(sensor_msgs::msg::PointField::UINT8, 2);
        assert_eq!(sensor_msgs::msg::PointField::INT16, 3);
        assert_eq!(sensor_msgs::msg::PointField::UINT16, 4);
        assert_eq!(sensor_msgs::msg::PointField::INT32, 5);
        assert_eq!(sensor_msgs::msg::PointField::FLOAT32, 7);
        assert_eq!(sensor_msgs::msg::PointField::FLOAT64, 8);
    }
}

