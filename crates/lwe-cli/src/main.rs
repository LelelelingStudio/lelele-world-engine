use lwe_core::{EntityId, EventRegistry, SystemAccess, SystemSchedule, World, WorldError};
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

#[derive(Debug, Clone, Serialize, Deserialize)]
struct PositionShift {
    entity: EntityId,
    dx: i32,
    dy: i32,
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
    let system_report = schedule.run(&mut world)?;

    let mut event_registry = EventRegistry::new();
    event_registry.register::<PositionShift, _>("example.position.shift", 1, |world, event| {
        let mut position: Position = world
            .get_component(event.entity, "example.position")?
            .ok_or(WorldError::MissingComponent {
                entity: event.entity,
                schema_id: "example.position".into(),
            })?;
        position.x += event.dx;
        position.y += event.dy;
        world.update_component(event.entity, "example.position", &position)
    })?;
    world.schedule_event(
        5,
        0,
        "example.position.shift",
        1,
        &PositionShift {
            entity: household,
            dx: 1,
            dy: 2,
        },
    )?;
    let event_reports = world.advance_with_events(10, &mut event_registry, 100)?;
    let processed_event_count = event_reports
        .iter()
        .map(|report| report.processed_sequences.len())
        .sum::<usize>();
    save_world(&world, &path)?;

    let registry = world.component_registry();
    let mut restored = load_world(&path, &registry)?;
    restored.resume()?;
    restored.schedule_event(
        11,
        0,
        "example.position.shift",
        1,
        &PositionShift {
            entity: household,
            dx: 0,
            dy: 1,
        },
    )?;
    let resumed_reports = restored.advance_with_events(1, &mut event_registry, 100)?;
    let resumed_event_count = resumed_reports
        .iter()
        .map(|report| report.processed_sequences.len())
        .sum::<usize>();
    save_world(&restored, &path)?;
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
    println!(
        "Systems executed: {}",
        system_report.executed_systems.join(", ")
    );
    println!(
        "Events processed: {} (including {} after reload)",
        processed_event_count + resumed_event_count,
        resumed_event_count
    );
    println!(
        "Household entity: {:?}, position after simulation: ({}, {})",
        household, position.x, position.y
    );
    println!("Saved and restored: {path}");
    Ok(())
}
