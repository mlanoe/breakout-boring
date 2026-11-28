//! Headless proof that the ported collision/score logic works end to end —
//! using Boring's in-house ECS (`World`, `Component`, `Resource`, `Time`).

use std::sync::Arc;
use breakout_boring::{
    apply_velocity, check_for_collisions, Ball, Brick, Collider, Component, Resource, Score, Time,
    Transform, Vec3, Velocity, World,
};

fn test_world() -> World {
    let mut world = World::new();
    world.insertResource(Arc::<str>::from("Score"), Arc::new(Score { count: 0 }) as Arc<dyn Resource>);
    let mut time = Time::new();
    time.advanceBy(0.016);
    world.insertResource(Arc::<str>::from("Time"), Arc::new(time) as Arc<dyn Resource>);
    world
}

fn step(world: &mut World) {
    apply_velocity(world);
    check_for_collisions(world);
    world.advanceTick();
}

#[test]
fn apply_velocity_moves_transform_by_velocity_times_dt() {
    let mut world = test_world();
    let ball = world.spawnEmpty();
    world.insertComponent(&ball, Arc::<str>::from("Ball"), Arc::new(Ball {}) as Arc<dyn Component>);
    world.insertComponent(&ball, Arc::<str>::from("Transform"), Arc::new(Transform::from_xyz(0.0, 0.0, 0.0)) as Arc<dyn Component>);
    world.insertComponent(&ball, Arc::<str>::from("Velocity"), Arc::new(Velocity { x: 100.0, y: 0.0 }) as Arc<dyn Component>);

    let brick = world.spawnEmpty();
    world.insertComponent(&brick, Arc::<str>::from("Transform"), Arc::new(Transform::from_xyz(10_000.0, 10_000.0, 0.0)) as Arc<dyn Component>);
    world.insertComponent(&brick, Arc::<str>::from("Collider"), Arc::new(Collider {}) as Arc<dyn Component>);
    world.insertComponent(&brick, Arc::<str>::from("Brick"), Arc::new(Brick {}) as Arc<dyn Component>);

    step(&mut world);

    let transform = world
        .getComponent(&ball, Arc::<str>::from("Transform"))
        .and_then(|c| c.boring_as_any().downcast_ref::<Transform>().cloned())
        .unwrap();
    let velocity = world
        .getComponent(&ball, Arc::<str>::from("Velocity"))
        .and_then(|c| c.boring_as_any().downcast_ref::<Velocity>().cloned())
        .unwrap();
    assert_eq!(velocity.x, 100.0);
    assert!(
        transform.translation.x > 0.0,
        "expected the ball to have moved in +x, got {}",
        transform.translation.x
    );
}

#[test]
fn collision_with_a_brick_despawns_it_and_increments_score() {
    let mut world = test_world();
    let ball = world.spawnEmpty();
    world.insertComponent(&ball, Arc::<str>::from("Ball"), Arc::new(Ball {}) as Arc<dyn Component>);
    world.insertComponent(&ball, Arc::<str>::from("Transform"), Arc::new(Transform::from_xyz(0.0, 0.0, 0.0)) as Arc<dyn Component>);
    world.insertComponent(&ball, Arc::<str>::from("Velocity"), Arc::new(Velocity { x: 0.0, y: 0.0 }) as Arc<dyn Component>);

    let brick = world.spawnEmpty();
    world.insertComponent(&brick, Arc::<str>::from("Brick"), Arc::new(Brick {}) as Arc<dyn Component>);
    world.insertComponent(&brick, Arc::<str>::from("Collider"), Arc::new(Collider {}) as Arc<dyn Component>);
    world.insertComponent(
        &brick,
        Arc::<str>::from("Transform"),
        Arc::new(Transform {
            translation: Vec3::new(0.0, 0.0, 0.0),
            scale: Vec3::new(20.0, 20.0, 1.0),
            ..Default::default()
        }) as Arc<dyn Component>,
    );

    step(&mut world);

    assert!(
        !world.isAlive(&brick),
        "expected the brick to have despawned on collision"
    );
    let score = world
        .getResource(Arc::<str>::from("Score"))
        .and_then(|r| r.boring_as_any().downcast_ref::<Score>().cloned())
        .unwrap();
    assert_eq!(score.count, 1, "expected the score to have incremented once");
}

#[test]
fn collision_reflects_ball_velocity() {
    let mut world = test_world();
    let ball = world.spawnEmpty();
    world.insertComponent(&ball, Arc::<str>::from("Ball"), Arc::new(Ball {}) as Arc<dyn Component>);
    world.insertComponent(&ball, Arc::<str>::from("Transform"), Arc::new(Transform::from_xyz(0.0, 0.0, 0.0)) as Arc<dyn Component>);
    world.insertComponent(&ball, Arc::<str>::from("Velocity"), Arc::new(Velocity { x: 5.0, y: -5.0 }) as Arc<dyn Component>);

    let brick = world.spawnEmpty();
    world.insertComponent(&brick, Arc::<str>::from("Brick"), Arc::new(Brick {}) as Arc<dyn Component>);
    world.insertComponent(&brick, Arc::<str>::from("Collider"), Arc::new(Collider {}) as Arc<dyn Component>);
    world.insertComponent(
        &brick,
        Arc::<str>::from("Transform"),
        Arc::new(Transform {
            translation: Vec3::new(0.0, -20.0, 0.0),
            scale: Vec3::new(100.0, 20.0, 1.0),
            ..Default::default()
        }) as Arc<dyn Component>,
    );

    step(&mut world);

    let velocity = world
        .getComponent(&ball, Arc::<str>::from("Velocity"))
        .and_then(|c| c.boring_as_any().downcast_ref::<Velocity>().cloned())
        .unwrap();
    assert_eq!(velocity.x, 5.0, "x should be unaffected by a Top collision");
    assert_eq!(velocity.y, 5.0, "y should have reflected (was moving down, hit from above)");
}
