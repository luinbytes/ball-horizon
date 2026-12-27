mod common;

use ball_horizon::{
    malfunctions::{FuelStarvation, StarvationAction},
    model::LifeSnapshot,
    telemetry::Telemetry,
};

fn life(fuel_liters: f32) -> LifeSnapshot {
    LifeSnapshot {
        oil_remaining_m: 500_000.0,
        ..common::life(fuel_liters)
    }
}

fn telemetry(race_position: u8) -> Telemetry {
    Telemetry {
        current_engine_rpm: 6_000.0,
        power_w: 80_000.0,
        torque_nm: 250.0,
        race_position,
        throttle: 255,
        boost_psi: 5.0,
        fuel: 0.0,
        ..common::telemetry()
    }
}

#[test]
fn empty_fuel_enables_throttle_restriction_only_during_free_roam() {
    let mut starvation = FuelStarvation::default();

    assert_eq!(
        starvation.update(&life(0.0), &telemetry(0)),
        Some(StarvationAction::Enable)
    );
    assert!(starvation.enabled());
    assert_eq!(
        starvation.update(&life(0.0), &telemetry(1)),
        Some(StarvationAction::Disable)
    );
    assert!(!starvation.enabled());
    assert_eq!(starvation.update(&life(10.0), &telemetry(0)), None);
}
