// src/main.rs
use std::collections::{HashMap, HashSet};
use std::time::Duration;

use rand::Rng;
use macroquad::prelude::*;

#[macro_use]
extern crate lazy_static;

const SCREEN_WIDTH: f32 = 800.0;
const SCREEN_HEIGHT: f32 = 600.0;
const PLAYER_SIZE: f32 = 20.0;
const BULLET_SIZE: f32 = 5.0;
const ENEMY_SIZE: f32 = 25.0;
const ROOM_WIDTH: usize = 20;
const ROOM_HEIGHT: usize = 15;

#[derive(Clone, Copy, PartialEq)]
enum CellType {
    Empty,
    Wall,
    Item,
}

struct Player {
    x: f32,
    y: f32,
    health: i32,
    speed: f32,
    damage: f32,
    tears_delay: f32,
    tears_timer: f32,
    shot_speed: f32,
    items: Vec<Item>,
}

struct Bullet {
    x: f32,
    y: f32,
    dx: f32,
    dy: f32,
    damage: f32,
    owner: BulletOwner,
}

enum BulletOwner {
    Player,
    Enemy,
}

struct Enemy {
    x: f32,
    y: f32,
    health: f32,
    speed: f32,
    damage: f32,
    attack_cooldown: f32,
    max_cooldown: f32,
    enemy_type: EnemyType,
}

#[derive(Clone)]
enum EnemyType {
    Basic,
    Shooter,
    Fast,
}

struct Item {
    x: f32,
    y: f32,
    item_type: ItemType,
}

#[derive(Clone)]
enum ItemType {
    Heart,
    Coin,
    Key,
    DamageUp,
    SpeedUp,
    FireRateUp,
    ShotSpeedUp,
}

struct Game {
    player: Player,
    bullets: Vec<Bullet>,
    enemies: Vec<Enemy>,
    items: Vec<Item>,
    room: [[CellType; ROOM_HEIGHT]; ROOM_WIDTH],
    score: u32,
    level: u32,
    game_over: bool,
    win: bool,
    room_transition: bool,
    next_room_direction: Option<Direction>,
}

#[derive(Clone, Copy)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Game {
    fn new() -> Self {
        let mut game = Game {
            player: Player {
                x: SCREEN_WIDTH / 2.0,
                y: SCREEN_HEIGHT / 2.0,
                health: 3,
                speed: 3.0,
                damage: 1.0,
                tears_delay: 0.3,
                tears_timer: 0.0,
                shot_speed: 5.0,
                items: Vec::new(),
            },
            bullets: Vec::new(),
            enemies: Vec::new(),
            items: Vec::new(),
            room: [[CellType::Empty; ROOM_HEIGHT]; ROOM_WIDTH],
            score: 0,
            level: 1,
            game_over: false,
            win: false,
            room_transition: false,
            next_room_direction: None,
        };
        
        game.generate_room();
        game.spawn_enemies();
        game
    }

    fn generate_room(&mut self) {
        for x in 0..ROOM_WIDTH {
            self.room[x][0] = CellType::Wall;
            self.room[x][ROOM_HEIGHT - 1] = CellType::Wall;
        }
        for y in 0..ROOM_HEIGHT {
            self.room[0][y] = CellType::Wall;
            self.room[ROOM_WIDTH - 1][y] = CellType::Wall;
        }
        
        let mut rng = rand::thread_rng();
        for _ in 0..(ROOM_WIDTH * ROOM_HEIGHT / 10) {
            let x = rng.gen_range(2..ROOM_WIDTH - 2);
            let y = rng.gen_range(2..ROOM_HEIGHT - 2);
            if (x as f32 * (SCREEN_WIDTH / ROOM_WIDTH as f32)).abs() - self.player.x > 50.0 &&
               (y as f32 * (SCREEN_HEIGHT / ROOM_HEIGHT as f32)).abs() - self.player.y > 50.0 {
                self.room[x][y] = CellType::Wall;
            }
        }
        
        self.room[ROOM_WIDTH/2][0] = CellType::Empty;
        self.room[ROOM_WIDTH/2][ROOM_HEIGHT-1] = CellType::Empty;
        self.room[0][ROOM_HEIGHT/2] = CellType::Empty;
        self.room[ROOM_WIDTH-1][ROOM_HEIGHT/2] = CellType::Empty;
    }

    fn spawn_enemies(&mut self) {
        let mut rng = rand::thread_rng();
        let num_enemies = 3 + self.level;
        
        for _ in 0..num_enemies {
            let mut x: f32;
            let mut y: f32;
            let mut valid_pos = false;
            
            while !valid_pos {
                x = rng.gen_range(50.0..SCREEN_WIDTH - 50.0);
                y = rng.gen_range(50.0..SCREEN_HEIGHT - 50.0);
                
                let dist_to_player = ((x - self.player.x).powi(2) + (y - self.player.y).powi(2)).sqrt();
                if dist_to_player > 100.0 {
                    let grid_x = (x / (SCREEN_WIDTH / ROOM_WIDTH as f32)) as usize;
                    let grid_y = (y / (SCREEN_HEIGHT / ROOM_HEIGHT as f32)) as usize;
                    
                    if grid_x < ROOM_WIDTH && grid_y < ROOM_HEIGHT && self.room[grid_x][grid_y] == CellType::Empty {
                        valid_pos = true;
                    }
                }
            }
            
            let enemy_type = match rng.gen_range(0..3) {
                0 => EnemyType::Basic,
                1 => EnemyType::Shooter,
                _ => EnemyType::Fast,
            };
            
            self.enemies.push(Enemy {
                x,
                y,
                health: match enemy_type {
                    EnemyType::Basic => 2.0,
                    EnemyType::Shooter => 1.5,
                    EnemyType::Fast => 1.0,
                },
                speed: match enemy_type {
                    EnemyType::Basic => 1.0,
                    EnemyType::Shooter => 0.8,
                    EnemyType::Fast => 2.0,
                },
                damage: match enemy_type {
                    EnemyType::Basic => 1.0,
                    EnemyType::Shooter => 0.5,
                    EnemyType::Fast => 1.5,
                },
                attack_cooldown: 0.0,
                max_cooldown: match enemy_type {
                    EnemyType::Shooter => 1.0,
                    _ => 999.0,
                },
                enemy_type,
            });
        }
    }

    fn update(&mut self, dt: f32) {
        if self.game_over || self.win {
            return;
        }
        
        self.player.tears_timer -= dt;
        
        if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
            self.player.y -= self.player.speed;
        }
        if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
            self.player.y += self.player.speed;
        }
        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
            self.player.x -= self.player.speed;
        }
        if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
            self.player.x += self.player.speed;
        }
        
        self.player.x = self.player.x.max(PLAYER_SIZE / 2.0).min(SCREEN_WIDTH - PLAYER_SIZE / 2.0);
        self.player.y = self.player.y.max(PLAYER_SIZE / 2.0).min(SCREEN_HEIGHT - PLAYER_SIZE / 2.0);
        
        let mouse_x = mouse_position().0;
        let mouse_y = mouse_position().1;
        
        if is_mouse_button_down(MouseButton::Left) && self.player.tears_timer <= 0.0 {
            let angle = (mouse_y - self.player.y).atan2(mouse_x - self.player.x);
            let dx = angle.cos() * self.player.shot_speed;
            let dy = angle.sin() * self.player.shot_speed;
            
            self.bullets.push(Bullet {
                x: self.player.x,
                y: self.player.y,
                dx,
                dy,
                damage: self.player.damage,
                owner: BulletOwner::Player,
            });
            
            self.player.tears_timer = self.player.tears_delay;
        }
        
        for i in (0..self.bullets.len()).rev() {
            let bullet = &mut self.bullets[i];
            bullet.x += bullet.dx * dt * 60.0;
            bullet.y += bullet.dy * dt * 60.0;
            
            if bullet.x < 0.0 || bullet.x > SCREEN_WIDTH || bullet.y < 0.0 || bullet.y > SCREEN_HEIGHT {
                self.bullets.remove(i);
                continue;
            }
            
            if let BulletOwner::Player = bullet.owner {
                for j in (0..self.enemies.len()).rev() {
                    let enemy = &self.enemies[j];
                    let dist = ((bullet.x - enemy.x).powi(2) + (bullet.y - enemy.y).powi(2)).sqrt();
                    
                    if dist < ENEMY_SIZE / 2.0 {
                        self.enemies[j].health -= bullet.damage;
                        
                        if self.enemies[j].health <= 0.0 {
                            self.score += match self.enemies[j].enemy_type {
                                EnemyType::Basic => 10,
                                EnemyType::Shooter => 15,
                                EnemyType::Fast => 5,
                            };
                            
                            if rand::random::<f32>() < 0.3 {
                                self.items.push(Item {
                                    x: enemy.x,
                                    y: enemy.y,
                                    item_type: match rand::random::<u8>() % 6 {
                                        0 => ItemType::Heart,
                                        1 => ItemType::Coin,
                                        2 => ItemType::Key,
                                        3 => ItemType::DamageUp,
                                        4 => ItemType::FireRateUp,
                                        _ => ItemType::ShotSpeedUp,
                                    },
                                });
                            }
                            
                            self.enemies.remove(j);
                        }
                        
                        self.bullets.remove(i);
                        break;
                    }
                }
            }
            
            if let BulletOwner::Enemy = bullet.owner {
                let dist = ((bullet.x - self.player.x).powi(2) + (bullet.y - self.player.y).powi(2)).sqrt();
                
                if dist < PLAYER_SIZE / 2.0 {
                    self.player.health -= 1;
                    self.bullets.remove(i);
                    
                    if self.player.health <= 0 {
                        self.game_over = true;
                    }
                }
            }
        }
        
        for i in 0..self.enemies.len() {
            let enemy = &mut self.enemies[i];
            
            let dx = self.player.x - enemy.x;
            let dy = self.player.y - enemy.y;
            let dist = (dx.powi(2) + dy.powi(2)).sqrt();
            
            if dist > 0.0 {
                enemy.x += (dx / dist) * enemy.speed * dt * 60.0;
                enemy.y += (dy / dist) * enemy.speed * dt * 60.0;
            }
            
            if let EnemyType::Shooter = enemy.enemy_type {
                enemy.attack_cooldown -= dt;
                
                if enemy.attack_cooldown <= 0.0 {
                    let angle = (self.player.y - enemy.y).atan2(self.player.x - enemy.x);
                    let dx = angle.cos() * 3.0;
                    let dy = angle.sin() * 3.0;
                    
                    self.bullets.push(Bullet {
                        x: enemy.x,
                        y: enemy.y,
                        dx,
                        dy,
                        damage: enemy.damage,
                        owner: BulletOwner::Enemy,
                    });
                    
                    enemy.attack_cooldown = enemy.max_cooldown;
                }
            }
        }
        
        for i in (0..self.items.len()).rev() {
            let item = &self.items[i];
            let dist = ((item.x - self.player.x).powi(2) + (item.y - self.player.y).powi(2)).sqrt();
            
            if dist < PLAYER_SIZE / 2.0 + 10.0 {
                match item.item_type {
                    ItemType::Heart => {
                        self.player.health = (self.player.health + 1).min(10);
                    }
                    ItemType::Coin => {
                        self.score += 5;
                    }
                    ItemType::Key => {
                        self.score += 10;
                    }
                    ItemType::DamageUp => {
                        self.player.damage += 0.5;
                    }
                    ItemType::SpeedUp => {
                        self.player.speed += 0.2;
                    }
                    ItemType::FireRateUp => {
                        self.player.tears_delay = (self.player.tears_delay - 0.05).max(0.05);
                    }
                    ItemType::ShotSpeedUp => {
                        self.player.shot_speed += 0.5;
                    }
                }
                
                self.player.items.push(item.item_type.clone());
                
                self.items.remove(i);
            }
        }
        
        if self.room_transition {
            if let Some(dir) = self.next_room_direction {
                match dir {
                    Direction::Up => self.player.y = SCREEN_HEIGHT - 30.0,
                    Direction::Down => self.player.y = 30.0,
                    Direction::Left => self.player.x = SCREEN_WIDTH - 30.0,
                    Direction::Right => self.player.x = 30.0,
                }
                
                self.room_transition = false;
                self.next_room_direction = None;
            }
        } else {
            if self.player.x < 20.0 && self.player.y > SCREEN_HEIGHT / 2.0 - 50.0 && self.player.y < SCREEN_HEIGHT / 2.0 + 50.0 {
                self.room_transition = true;
                self.next_room_direction = Some(Direction::Right);
            } else if self.player.x > SCREEN_WIDTH - 20.0 && self.player.y > SCREEN_HEIGHT / 2.0 - 50.0 && self.player.y < SCREEN_HEIGHT / 2.0 + 50.0 {
                self.room_transition = true;
                self.next_room_direction = Some(Direction::Left);
            } else if self.player.y < 20.0 && self.player.x > SCREEN_WIDTH / 2.0 - 50.0 && self.player.x < SCREEN_WIDTH / 2.0 + 50.0 {
                self.room_transition = true;
                self.next_room_direction = Some(Direction::Down);
            } else if self.player.y > SCREEN_HEIGHT - 20.0 && self.player.x > SCREEN_WIDTH / 2.0 - 50.0 && self.player.x < SCREEN_WIDTH / 2.0 + 50.0 {
                self.room_transition = true;
                self.next_room_direction = Some(Direction::Up);
            }
        }
        
        if self.enemies.is_empty() && !self.room_transition {
            self.win = true;
        }
    }

    fn draw(&self) {
        clear_background(Color::from_rgba(20, 20, 30, 255));
        
        for x in 0..ROOM_WIDTH {
            for y in 0..ROOM_HEIGHT {
                if self.room[x][y] == CellType::Wall {
                    let cell_width = SCREEN_WIDTH / ROOM_WIDTH as f32;
                    let cell_height = SCREEN_HEIGHT / ROOM_HEIGHT as f32;
                    
                    draw_rectangle(
                        x as f32 * cell_width,
                        y as f32 * cell_height,
                        cell_width,
                        cell_height,
                        Color::from_rgba(80, 60, 40, 255),
                    );
                }
            }
        }
        
        draw_circle(self.player.x, self.player.y, PLAYER_SIZE / 2.0, YELLOW);
        
        let mouse_x = mouse_position().0;
        let mouse_y = mouse_position().1;
        let eye_angle = (mouse_y - self.player.y).atan2(mouse_x - self.player.x);
        let eye_x = self.player.x + (eye_angle.cos() * PLAYER_SIZE / 3.0);
        let eye_y = self.player.y + (eye_angle.sin() * PLAYER_SIZE / 3.0);
        draw_circle(eye_x, eye_y, PLAYER_SIZE / 6.0, BLACK);
        
        for bullet in &self.bullets {
            let color = match bullet.owner {
                BulletOwner::Player => ORANGE,
                BulletOwner::Enemy => RED,
            };
            draw_circle(bullet.x, bullet.y, BULLET_SIZE, color);
        }
        
        for enemy in &self.enemies {
            let color = match enemy.enemy_type {
                EnemyType::Basic => Color::from_rgba(180, 60, 60, 255),
                EnemyType::Shooter => Color::from_rgba(60, 180, 60, 255),
                EnemyType::Fast => Color::from_rgba(60, 60, 180, 255),
            };
            
            draw_circle(enemy.x, enemy.y, ENEMY_SIZE / 2.0, color);
            
            let eye_dist = ENEMY_SIZE / 4.0;
            let eye_size = ENEMY_SIZE / 6.0;
            draw_circle(enemy.x - eye_dist / 2.0, enemy.y - eye_dist / 2.0, eye_size, BLACK);
            draw_circle(enemy.x + eye_dist / 2.0, enemy.y - eye_dist / 2.0, eye_size, BLACK);
        }
        
        for item in &self.items {
            let (color, shape) = match item.item_type {
                ItemType::Heart => (RED, "♥"),
                ItemType::Coin => (GOLD, "●"),
                ItemType::Key => (YELLOW, "K"),
                ItemType::DamageUp => (ORANGE, "↑"),
                ItemType::SpeedUp => (GREEN, "→"),
                ItemType::FireRateUp => (BLUE, "⚡"),
                ItemType::ShotSpeedUp => (PURPLE, "✈"),
            };
            
            draw_text(
                shape,
                item.x - 5.0,
                item.y + 5.0,
                20.0,
                color,
            );
        }
        
        draw_text(format!("Health: {}", self.player.health).as_str(), 10.0, 20.0, 20.0, WHITE);
        draw_text(format!("Score: {}", self.score).as_str(), 10.0, 45.0, 20.0, WHITE);
        draw_text(format!("Level: {}", self.level).as_str(), 10.0, 70.0, 20.0, WHITE);
        draw_text(format!("Damage: {:.1}", self.player.damage).as_str(), 10.0, 95.0, 20.0, WHITE);
        
        let mut effect_y = 120.0;
        for item in &self.player.items {
            let effect_text = match item {
                ItemType::DamageUp => "Damage UP",
                ItemType::SpeedUp => "Speed UP",
                ItemType::FireRateUp => "Fire Rate UP",
                ItemType::ShotSpeedUp => "Shot Speed UP",
                _ => continue,
            };
            
            draw_text(effect_text, 10.0, effect_y, 16.0, GREEN);
            effect_y += 20.0;
        }
        
        if self.game_over {
            draw_text("GAME OVER", SCREEN_WIDTH / 2.0 - 80.0, SCREEN_HEIGHT / 2.0, 40.0, RED);
            draw_text("Press R to restart", SCREEN_WIDTH / 2.0 - 100.0, SCREEN_HEIGHT / 2.0 + 40.0, 20.0, WHITE);
        } else if self.win {
            draw_text("LEVEL COMPLETE!", SCREEN_WIDTH / 2.0 - 120.0, SCREEN_HEIGHT / 2.0, 40.0, GREEN);
            draw_text("Press SPACE to advance", SCREEN_WIDTH / 2.0 - 130.0, SCREEN_HEIGHT / 2.0 + 40.0, 20.0, WHITE);
        } else if self.room_transition {
            draw_text("Entering new room...", SCREEN_WIDTH / 2.0 - 100.0, SCREEN_HEIGHT / 2.0, 30.0, YELLOW);
        }
    }
    
    fn restart(&mut self) {
        *self = Game::new();
    }
    
    fn advance_level(&mut self) {
        self.level += 1;
        self.player.x = SCREEN_WIDTH / 2.0;
        self.player.y = SCREEN_HEIGHT / 2.0;
        self.bullets.clear();
        self.enemies.clear();
        self.items.clear();
        self.generate_room();
        self.spawn_enemies();
        self.win = false;
    }
}

#[macroquad::main("Isaac-like Game")]
async fn main() {
    let mut game = Game::new();
    let mut time = 0.0;
    const FRAME_TIME: f32 = 1.0 / 60.0;
    
    loop {
        time += get_frame_time();
        
        while time >= FRAME_TIME {
            time -= FRAME_TIME;
            
            if is_key_pressed(KeyCode::R) && game.game_over {
                game.restart();
            }
            
            if is_key_pressed(KeyCode::Space) && game.win {
                game.advance_level();
            }
            
            game.update(FRAME_TIME);
        }
        
        game.draw();
        
        next_frame().await;
    }
}