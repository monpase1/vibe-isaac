# Isaac Clone

A simplified clone of The Binding of Isaac game implemented in Rust using the Macroquad framework.

## Features

- Player movement with WASD or arrow keys
- Shooting mechanics with mouse aiming
- Multiple enemy types (Basic, Shooter, Fast)
- Item collection system with various power-ups
- Room-based progression with transitions
- Health, damage, fire rate, and speed upgrades
- Score tracking system

## Controls

- **Movement**: WASD or Arrow Keys
- **Shooting**: Mouse left click
- **Restart**: R key (when game over)
- **Advance Level**: Space bar (when level complete)

## Items

- **Heart (♥)**: Increases health
- **Coin (●)**: Increases score
- **Key (K)**: Increases score
- **Damage Up (↑)**: Increases damage
- **Speed Up (→)**: Increases movement speed
- **Fire Rate Up (⚡)**: Increases shooting speed
- **Shot Speed Up (✈)**: Increases bullet speed

## Enemies

- **Red Enemy**: Basic enemy with moderate health and speed
- **Green Enemy**: Shooter enemy that fires back at the player
- **Blue Enemy**: Fast enemy with low health but high speed

## Requirements

- Rust 1.70+
- Cargo

## Installation and Running

1. Make sure you have Rust installed on your system
2. Clone this repository
3. Run the following commands:

```bash
cargo run
```

## Game Mechanics

- Survive by defeating all enemies in each room
- Collect items to upgrade your character
- Navigate through rooms to progress
- Each level increases enemy count
- Avoid enemy projectiles and contact damage

## Project Structure

- `src/main.rs`: Main game logic implementation
- `Cargo.toml`: Dependency management

## License

This project is licensed under the MIT License - see the LICENSE file for details.
