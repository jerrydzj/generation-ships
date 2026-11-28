//! The world must stay plain data that serializes.

mod common;

/// Checkpoints, save files and agent benchmarks all need the world to be plain data.
/// This fails to compile or run if someone adds state that cannot be serialized.
#[test]
fn the_world_is_plain_serializable_data() {
    let (sim, _) = common::run_voyage(&common::first_launch(), 7, 30);
    let world = sim.world();
    let json = serde_json::to_value(world).expect("the world serializes");
    assert_eq!(json["now"], 30 * 24);
    assert_eq!(
        json["crew"]["members"][0]["name"],
        world.crew.members[0].name
    );
}
