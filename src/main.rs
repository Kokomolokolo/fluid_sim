use bevy::prelude::*;
use rand::Rng;




fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_message::<SpawnParticlesMessage>()
        .add_systems(Update, (
            apply_forces_and_move, 
            check_wall_collision, 
            sync_transform).chain()
        )

        .add_systems(Update, 
            (keyboard_input, spawn_random_particles)
        )
        .run();
}
// KOMPONENTEN
#[derive(Component)]
pub struct Particle;

#[derive(Component)]
pub struct Velocity(pub Vec2);

#[derive(Component)]
pub struct Position(pub Vec2);

#[derive(Component)]
pub struct FluidProperties {
    pub density: f32,
    pub pressure: f32,

    pub sph_force: Vec2, 
}

// Messages
#[derive(Message)]
pub struct SpawnParticlesMessage;

const RADIUS: f32 = 10.0;


fn setup(
    mut commands: Commands, 
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>
) {
    commands.spawn(Camera2d);
}

fn keyboard_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut commands: Commands,
    mut spawn_writer: MessageWriter<SpawnParticlesMessage>,
) {
    if keyboard.just_pressed(KeyCode::KeyE) || mouse.just_pressed(MouseButton::Left) {
        spawn_writer.write(SpawnParticlesMessage);
    }
}

fn spawn_random_particles(
    window: Single<&Window>, 
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut messages: MessageReader<SpawnParticlesMessage>,
) {
    let mut rng = rand::thread_rng();

    let half_w = window.width() / 2.0;
    let half_h = window.height() / 2.0;

    for message in messages.read() {
        for i in 0..10 {
            let random_pos = Vec2::new(
                rng.gen_range(-half_w..half_w),
                rng.gen_range(-half_h..half_h)
            );
    
            commands.spawn((
                Mesh2d(
                    meshes.add(Circle::new(10.))
                ),
                MeshMaterial2d(materials.add(Color::hsl(40., 0.95, 0.7))),
                Transform::from_xyz(50., 50., 50.),
                Particle,
                Velocity(Vec2::new(1000., 3.0)),
                Position(random_pos),
                FluidProperties {
                    density: 1000.0,
                    pressure: 0.0,
                    sph_force: Vec2::ZERO,
                }
            ));
        }
    }
}

fn apply_forces_and_move(
    time: Res<Time>, 
    mut query: Query<(&mut Position, &mut Velocity, &FluidProperties), With<Particle>>,
) 
{
    let dt = time.delta_secs();

    let gravity = Vec2::new(0.0, -200.0);

    for (mut pos, mut vel, mut properties) in query.iter_mut() {
        
        // Hier dann die andereren Kräfte auch hin, aber soweit bin ich noch nicht
        let acceleration = gravity;

        vel.0 += acceleration * dt;
        pos.0 += vel.0 * dt;
    }
}


fn check_wall_collision(
    mut query: Query<(&mut Position, &mut Velocity, &FluidProperties), With<Particle>>,
    window: Single<&Window>,
) {
    let damping = 0.8;

    let right_wall = window.width() / 2.0;
    let left_wall = -right_wall;
    let top_wall = window.height() / 2.0;
    let bottom_wall = -top_wall;

    for (mut pos, mut vel, _) in query.iter_mut() {
        // --- X-Achse ---
        if pos.0.x + RADIUS > right_wall {
            pos.0.x = right_wall - RADIUS;
            vel.0.x *= -damping;
        } else if pos.0.x - RADIUS < left_wall {
            pos.0.x = left_wall + RADIUS;
            vel.0.x *= -damping;
        }

        // --- Y-Achse ---
        if pos.0.y + RADIUS > top_wall {
            pos.0.y = top_wall - RADIUS;
            vel.0.y *= -damping;
        } else if pos.0.y - RADIUS < bottom_wall {
            pos.0.y = bottom_wall + RADIUS;
            vel.0.y *= -damping;
        }
    }
}

fn sync_transform(mut query: Query<(&Position, &mut Transform), With<Particle>>) {
    for (pos, mut transform) in query.iter_mut() {
        transform.translation.x = pos.0.x;
        transform.translation.y = pos.0.y;
    }
}