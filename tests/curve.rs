use u_fanctl::domain::curve::{default_points, evaluate, validate, CurvePoint};

#[test]
fn default_curve_matches_expected_speeds() {
    let points = default_points();

    let cases = [
        (20.0, 5),
        (30.0, 5),
        (35.0, 12),
        (40.0, 20),
        (55.0, 50),
        (65.0, 70),
        (100.0, 100),
        (120.0, 100),
    ];

    for (temperature, expected) in cases {
        assert_eq!(
            evaluate(&points, temperature),
            expected,
            "温度 {temperature}"
        );
    }
}

#[test]
fn uses_first_point_below_range() {
    let points = vec![
        CurvePoint {
            temperature: 35,
            speed: 30,
        },
        CurvePoint {
            temperature: 80,
            speed: 90,
        },
    ];

    assert_eq!(evaluate(&points, 20.0), 30);
}

#[test]
fn rejects_below_minimum_speed() {
    let points = vec![
        CurvePoint {
            temperature: 30,
            speed: 0,
        },
        CurvePoint {
            temperature: 100,
            speed: 0,
        },
    ];

    assert_eq!(validate(&points), Err("曲线转速必须在 5-100 之间"));
}

#[test]
fn rejects_decreasing_speed() {
    let points = vec![
        CurvePoint {
            temperature: 30,
            speed: 100,
        },
        CurvePoint {
            temperature: 40,
            speed: 50,
        },
    ];

    assert_eq!(validate(&points), Err("曲线转速必须非递减"));
}

#[test]
fn rejects_repeated_temperature() {
    let points = vec![
        CurvePoint {
            temperature: 30,
            speed: 10,
        },
        CurvePoint {
            temperature: 30,
            speed: 20,
        },
    ];

    assert_eq!(validate(&points), Err("曲线温度必须递增"));
}

#[test]
fn rejects_out_of_range_speed() {
    let points = vec![
        CurvePoint {
            temperature: 30,
            speed: 101,
        },
        CurvePoint {
            temperature: 40,
            speed: 100,
        },
    ];

    assert_eq!(validate(&points), Err("曲线转速必须在 5-100 之间"));
}

#[test]
fn rejects_single_point() {
    let points = vec![CurvePoint {
        temperature: 30,
        speed: 10,
    }];

    assert_eq!(validate(&points), Err("曲线至少需要两个点"));
}
