use lwe_core::{SystemAccess, SystemSchedule, World};
use lwe_storage::{load_world, save_world};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
struct Position {
    x: i32,
    y: i32,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
struct Velocity {
    x: i32,
    y: i32,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "example-world.lwe-save".into());
    let mut world = World::new(2026);
    world.register_component_schema::<Position>("example.position", 1)?;
    world.register_component_schema::<Velocity>("example.velocity", 1)?;
    world.start()?;

    let household = world.create_entity()?;
    world.attach_component(household, "example.position", &Position { x: 12, y: 34 })?;
    world.attach_component(household, "example.velocity", &Velocity { x: 2, y: -1 })?;

    let mut schedule = SystemSchedule::new();
    schedule.add_system(
        "movement",
        0,
        SystemAccess::default()
            .read("example.velocity")
            .write("example.position"),
        |world| {
            world.for_each2_mut::<Position, Velocity, _>(
                "example.position",
                "example.velocity",
                |_, position, velocity| {
                    position.x += velocity.x;
                    position.y += velocity.y;
                },
            )
        },
    )?;
    let report = schedule.run(&mut world)?;
    world.advance(10)?;
    save_world(&world, &path)?;

    let registry = world.component_registry();
    let restored = load_world(&path, &registry)?;
    let position: Position = restored
        .get_component(household, "example.position")?
        .ok_or("saved position component was missing")?;

    println!("Lelele World Engine — powered by Leleleling Studio");
    println!(
        "World seed: {}, tick: {}, entities: {}",
        restored.seed(),
        restored.tick(),
        restored.entity_count()
    );
    println!("Systems executed: {}", report.executed_systems.join(", "));
    println!(
        "Household entity: {:?}, position after simulation: ({}, {})",
        household, position.x, position.y
    );
    println!("Saved and restored: {path}");
    Ok(())
}
