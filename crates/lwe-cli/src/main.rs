use lwe_core::World;
use lwe_storage::{load_world, save_world};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "example-world.lwe-save".into());
    let mut world = World::new(2026);
    world.start()?;
    let household = world.create_entity()?;
    world.advance(10)?;
    save_world(&world, &path)?;
    let restored = load_world(&path)?;
    println!("Lelele World Engine — powered by Leleleling Studio");
    println!(
        "World seed: {}, tick: {}, entities: {}, sample entity: {:?}",
        restored.seed(),
        restored.tick(),
        restored.entity_count(),
        household
    );
    println!("Saved and restored: {path}");
    Ok(())
}
