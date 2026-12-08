use crate::domain::fan::{MAX_SPEED, MIN_SPEED};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CurvePoint {
    pub temperature: i32,
    pub speed: i32,
}

pub fn default_points() -> Vec<CurvePoint> {
    vec![
        CurvePoint {
            temperature: 30,
            speed: 5,
        },
        CurvePoint {
            temperature: 40,
            speed: 20,
        },
        CurvePoint {
            temperature: 50,
            speed: 40,
        },
        CurvePoint {
            temperature: 60,
            speed: 60,
        },
        CurvePoint {
            temperature: 70,
            speed: 80,
        },
        CurvePoint {
            temperature: 80,
            speed: 100,
        },
        CurvePoint {
            temperature: 90,
            speed: 100,
        },
        CurvePoint {
            temperature: 100,
            speed: 100,
        },
    ]
}

pub fn validate(points: &[CurvePoint]) -> Result<(), &'static str> {
    if points.len() < 2 {
        return Err("曲线至少需要两个点");
    }

    if points.len() > 32 {
        return Err("曲线最多支持 32 个点");
    }

    if points
        .iter()
        .any(|point| !(0..=110).contains(&point.temperature))
    {
        return Err("曲线温度必须在 0-110 之间");
    }

    if points
        .iter()
        .any(|point| !(MIN_SPEED..=MAX_SPEED).contains(&point.speed))
    {
        return Err("曲线转速必须在 5-100 之间");
    }

    for pair in points.windows(2) {
        if pair[1].temperature <= pair[0].temperature {
            return Err("曲线温度必须递增");
        }

        if pair[1].speed < pair[0].speed {
            return Err("曲线转速必须非递减");
        }
    }

    Ok(())
}

pub fn evaluate(points: &[CurvePoint], temperature: f64) -> i32 {
    if points.is_empty() || temperature.is_nan() {
        return MAX_SPEED;
    }

    if temperature <= points[0].temperature as f64 {
        return clamp(points[0].speed);
    }

    if temperature > points[points.len() - 1].temperature as f64 {
        return MAX_SPEED;
    }

    for index in 1..points.len() {
        if temperature > points[index].temperature as f64 {
            continue;
        }

        let previous = points[index - 1];
        let current = points[index];
        let ratio = (temperature - previous.temperature as f64)
            / (current.temperature - previous.temperature) as f64;
        let speed = previous.speed as f64 + ratio * (current.speed - previous.speed) as f64;

        return clamp(speed.round_ties_even() as i32);
    }

    MAX_SPEED
}

fn clamp(speed: i32) -> i32 {
    speed.clamp(MIN_SPEED, MAX_SPEED)
}
