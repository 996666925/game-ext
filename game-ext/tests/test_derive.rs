use game_ext::godot_constants;

#[godot_constants]
#[godot(via = i32)]
pub enum PlayerState {
    #[default]
    Idle,
    Run,
    Jump,
    Attack,
}

// Test: PlayerStateConstants should be generated with the right constants
#[test]
fn test_constants_values() {
    assert_eq!(PlayerStateEnum::IDLE, 0);
    assert_eq!(PlayerStateEnum::RUN, 1);
    assert_eq!(PlayerStateEnum::JUMP, 2);
    assert_eq!(PlayerStateEnum::ATTACK, 3);
}
