use ball_horizon::{model::LifeSnapshot, telemetry::Telemetry};

pub fn telemetry() -> Telemetry {
    Telemetry {
        race_on: true,
        timestamp_ms: 1_000,
        engine_max_rpm: 8_000.0,
        current_engine_rpm: 7_200.0,
        yaw: 0.0,
        power_w: 0.0,
        torque_nm: 0.0,
        race_position: 2,
        throttle: 128,
        car_ordinal: 42,
        num_cylinders: 4,
        position: [0.0; 3],
        speed_mps: 20.0,
        boost_psi: 0.0,
        fuel: 1.0,
        gear: 4,
    }
}

#[allow(dead_code)]
pub fn life(fuel_liters: f32) -> LifeSnapshot {
    LifeSnapshot {
        car_ordinal: 42,
        fuel_liters,
        fuel_percent: fuel_liters / 60.0,
        odometer_m: 0.0,
        trip_m: 0.0,
        average_mpg: None,
        average_km_per_liter: None,
        oil_remaining_m: 0.0,
        is_usage_paused: false,
    }
}
