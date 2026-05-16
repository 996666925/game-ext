use game_ext::GodotConstants;
use godot::prelude::*;

#[derive(GodotConvert, Var, Export, GodotConstants, Debug, Clone, Copy, PartialEq, Eq)]
#[godot(via = i32)]
pub enum PlayerState {
    Idle = 0,
    Run = 1,
    Jump = 2,
    Attack = 3,
}

// Test: PlayerStateConstants should be generated with the right constants
#[test]
fn test_constants_values() {
    assert_eq!(PlayerStateEnum::IDLE, 0);
    assert_eq!(PlayerStateEnum::RUN, 1);
    assert_eq!(PlayerStateEnum::JUMP, 2);
    assert_eq!(PlayerStateEnum::ATTACK, 3);
}
