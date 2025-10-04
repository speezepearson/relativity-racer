#[derive(Debug, Clone, Copy, PartialEq)]
struct Point {
    x: f64,
    y: f64,
}

impl Point {
    fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
    fn to_vec(&self) -> Vector {
        Vector::<MaybeZero>::new(self.x, self.y)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct MaybeZero;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Nonzero;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Vector<Z = MaybeZero> {
    dx: f64,
    dy: f64,
    _phantom: std::marker::PhantomData<Z>,
}

impl Vector<MaybeZero> {
    fn zero() -> Self {
        Self {
            dx: 0.0,
            dy: 0.0,
            _phantom: std::marker::PhantomData,
        }
    }
    fn new(dx: f64, dy: f64) -> Self {
        Self {
            dx,
            dy,
            _phantom: std::marker::PhantomData,
        }
    }
}

impl<Z> Vector<Z> {
    fn as_maybezero(&self) -> Vector<MaybeZero> {
        Vector {
            dx: self.dx,
            dy: self.dy,
            _phantom: std::marker::PhantomData,
        }
    }
    fn dot<Z2>(&self, other: &Vector<Z2>) -> f64 {
        self.dx * other.dx + self.dy * other.dy
    }
    fn norm(&self) -> f64 {
        self.norm2().sqrt()
    }
    fn norm2(&self) -> f64 {
        self.dx * self.dx + self.dy * self.dy
    }
    fn as_nonzero(&self) -> Option<Vector<Nonzero>> {
        if self.norm() == 0.0 {
            None
        } else {
            Some(Vector {
                dx: self.dx,
                dy: self.dy,
                _phantom: std::marker::PhantomData,
            })
        }
    }
}

impl Vector<Nonzero> {
    fn new(dx: f64, dy: f64) -> Option<Self> {
        if dx == 0.0 && dy == 0.0 {
            None
        } else {
            Some(Self {
                dx,
                dy,
                _phantom: std::marker::PhantomData,
            })
        }
    }
    fn unit(&self) -> Vector<Nonzero> {
        let norm = self.norm();
        Vector {
            dx: self.dx / norm,
            dy: self.dy / norm,
            _phantom: std::marker::PhantomData,
        }
    }
    fn parperp(&self, other: &Vector<Nonzero>) -> (Vector, Vector) {
        let par = *other * (self.dot(other) / other.norm2());
        let perp = *self - par;
        (par, perp)
    }
}

impl std::ops::Sub<Point> for Point {
    type Output = Vector;
    fn sub(self, other: Point) -> Self::Output {
        Vector::<MaybeZero>::new(self.x - other.x, self.y - other.y)
    }
}
impl<Z> std::ops::Add<Vector<Z>> for Point {
    type Output = Point;
    fn add(self, other: Vector<Z>) -> Self::Output {
        Point {
            x: self.x + other.dx,
            y: self.y + other.dy,
        }
    }
}
impl<Z> std::ops::Sub<Vector<Z>> for Point {
    type Output = Point;
    fn sub(self, other: Vector<Z>) -> Self::Output {
        Point {
            x: self.x - other.dx,
            y: self.y - other.dy,
        }
    }
}
impl<Z, Z2> std::ops::Sub<Vector<Z2>> for Vector<Z> {
    type Output = Vector<MaybeZero>;
    fn sub(self, other: Vector<Z2>) -> Self::Output {
        Vector::<MaybeZero>::new(self.dx - other.dx, self.dy - other.dy)
    }
}
impl<Z, Z2> std::ops::Add<Vector<Z2>> for Vector<Z> {
    type Output = Vector<MaybeZero>;
    fn add(self, other: Vector<Z2>) -> Self::Output {
        Vector::<MaybeZero>::new(self.dx + other.dx, self.dy + other.dy)
    }
}
impl<Z> std::ops::Mul<f64> for Vector<Z> {
    type Output = Vector<MaybeZero>;
    fn mul(self, other: f64) -> Self::Output {
        Vector {
            dx: self.dx * other,
            dy: self.dy * other,
            _phantom: std::marker::PhantomData,
        }
    }
}
impl<Z> std::ops::Div<f64> for Vector<Z> {
    type Output = Self;
    fn div(self, other: f64) -> Self::Output {
        Self {
            dx: self.dx / other,
            dy: self.dy / other,
            _phantom: std::marker::PhantomData,
        }
    }
}
impl<Z> std::ops::Neg for Vector<Z> {
    type Output = Self;
    fn neg(self) -> Self::Output {
        Self {
            dx: -self.dx,
            dy: -self.dy,
            _phantom: std::marker::PhantomData,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Event {
    t: f64,
    r: Point,
}

impl std::fmt::Display for Event {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "([{}], {}, {})", self.t, self.r.x, self.r.y)
    }
}

impl Event {
    fn new(t: f64, x: f64, y: f64) -> Self {
        Self {
            t,
            r: Point::new(x, y),
        }
    }
    fn ds2(&self, other: &Event) -> f64 {
        let dt = self.t - other.t;
        let dx = self.r - other.r;
        dt * dt - dx.norm2()
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Interval {
    dt: f64,
    dr: Vector,
}

impl std::fmt::Display for Interval {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "([{}], {}, {})", self.dt, self.dr.dx, self.dr.dy)
    }
}

impl Interval {
    fn new(dt: f64, dx: f64, dy: f64) -> Self {
        Self {
            dt,
            dr: Vector::<MaybeZero>::new(dx, dy),
        }
    }

    fn ds2(&self) -> f64 {
        self.dt * self.dt - self.dr.norm2()
    }

    fn is_timelike(&self) -> bool {
        self.ds2() > 0.0
    }

    fn is_spacelike(&self) -> bool {
        self.ds2() < 0.0
    }

    fn is_lightlike(&self) -> bool {
        self.ds2() == 0.0
    }
}

impl std::ops::Add<Interval> for Event {
    type Output = Self;
    fn add(self, other: Interval) -> Self::Output {
        Self {
            t: self.t + other.dt,
            r: self.r + other.dr,
        }
    }
}
impl std::ops::Sub<Interval> for Event {
    type Output = Self;
    fn sub(self, other: Interval) -> Self::Output {
        Self {
            t: self.t - other.dt,
            r: self.r - other.dr,
        }
    }
}
impl std::ops::Sub<Event> for Event {
    type Output = Interval;
    fn sub(self, other: Self) -> Self::Output {
        Interval {
            dt: self.t - other.t,
            dr: self.r - other.r,
        }
    }
}
impl std::ops::Mul<f64> for Interval {
    type Output = Self;
    fn mul(self, other: f64) -> Self::Output {
        Self {
            dt: self.dt * other,
            dr: self.dr * other,
        }
    }
}
impl std::ops::Div<f64> for Interval {
    type Output = Self;
    fn div(self, other: f64) -> Self::Output {
        Self {
            dt: self.dt / other,
            dr: self.dr / other,
        }
    }
}

/// The trajectory of a subluminal object.
/// It has a nonempty list of snapshots; the object is assumed to have been at rest before the first snapshot,
/// and moving at constant velocity after the last snapshot and during the intervals between snapshots.
#[derive(Debug, Clone)]
struct Trajectory {
    snapshot0: Event,
    snapshots: Vec<Event>,
}

impl Trajectory {
    fn new(snapshot0: Event, snapshots: Vec<Event>) -> Self {
        Self {
            snapshot0,
            snapshots,
        }
    }

    fn push(&mut self, snapshot: Event) {
        if (snapshot - *self.last()).is_spacelike() {
            panic!("refusing to push to trajectory: new event is spacelike separated from the last one")
        }
        self.snapshots.push(snapshot);
    }

    fn first(&self) -> &Event {
        &self.snapshot0
    }
    fn last(&self) -> &Event {
        self.snapshots.last().unwrap_or(&self.snapshot0)
    }

    /// Find the point on the trajectory that is on the past lightcone of the given event.
    fn interpolate_on_past_lightcone(&self, ev: &Event) -> Event {
        let dist_from_snapshot0_to_ev = (ev.r - self.snapshot0.r).norm();
        let snap_long_ago = Event {
            t: ev.t - (dist_from_snapshot0_to_ev + 1.0),
            r: self.snapshot0.r,
        };
        // println!("long ago: {}", snap_long_ago);
        let vf = match self.snapshots.len() {
            0 => Vector::<MaybeZero>::zero(),
            1 => {
                let (a, b) = (self.snapshot0, self.snapshots[0]);
                (b.r - a.r) / (b.t - a.t)
            }
            _ => {
                let (a, b) = (
                    self.snapshots[self.snapshots.len() - 2],
                    self.snapshots[self.snapshots.len() - 1],
                );
                (b.r - a.r) / (b.t - a.t)
            }
        };
        let snap_later = *self.last()
            + Interval::new(
                ev.t + 1.0 - self.last().t,
                (ev.t + 1.0 - self.last().t) * vf.dx,
                (ev.t + 1.0 - self.last().t) * vf.dy,
            );
        let first_snap_slice = [self.snapshot0];
        let events = first_snap_slice
            .iter()
            .chain(self.snapshots.iter())
            .chain([&snap_later]);
        let events_vec = events.collect::<Vec<_>>();
        let events = events_vec.iter();

        let mut prev: &Event = &snap_long_ago;
        for next in events {
            // println!("looking between {} and {} for shadow of {}", prev, next, ev);
            // println!("  prev ds2={}, next ds2={}", prev.ds2(ev), next.ds2(ev));
            // if prev.ds2(ev) > 0.0 && next.ds2(ev) < 0.0 {
            //     println!("here we are");
            // }
            if let Some(res) = interpolate_on_lightcone(ev, (prev, next)) {
                return res;
            }
            prev = next;
        }
        eprintln!(
            "Failed to find intersection for ev={}, trajectory at {}",
            ev, self.snapshot0
        );
        eprintln!("  snapshots.len()={}", self.snapshots.len());
        eprintln!("  snap_long_ago={}", snap_long_ago);
        eprintln!("  snap_now={}", snap_later);
        panic!("failed to find intersection point, but it *must* exist");
    }
}

/// Return the event between `e0` (inclusive) and `ef` (exclusive) which is on the past lightcone of `ev`.
fn interpolate_on_lightcone(ev: &Event, (e0, ef): (&Event, &Event)) -> Option<Event> {
    if e0.t > ef.t {
        return interpolate_on_lightcone(ev, (ef, e0));
    }

    if e0.t <= ev.t && (ev.t - e0.t).powf(2.0) == (ev.r - e0.r).norm2() {
        return Some(*e0);
    }

    // Choose a coordinate system centered on ev, where the object's velocity is in the +x direction.
    // We want to find where
    // 0 = ds^2
    //   = t^2 - ((x0+vt)^2 + y^2)
    // where v is the velocity between e0 and ef
    //       x0 is the displacement of the object at time 0 (i.e. ev.t) parallel to the velocity
    //       y is the displacement of the object perpendicular to the velocity
    // https://www.wolframalpha.com/input?i=solve+0+%3D+t%5E2+-+%28%28x%2Bvt%29%5E2+%2B+y%5E2%29+for+t
    // t = (v x plusminus sqrt(-v^2 y^2 + x^2 + y^2))/(1 - v^2) and v^2 !=1

    // The object's velocity
    let v = (ef.r - e0.r) / (ef.t - e0.t);
    if v.norm2() >= 1.0 {
        return None;
    }
    let v = match v.as_nonzero() {
        None => {
            // Object is at rest; easy case
            let dist = (ev.r - e0.r).norm();
            let t = ev.t - dist;
            if t < e0.t || t >= ef.t {
                return None;
            }
            return Some(Event { t, r: e0.r });
        }
        Some(v) => v,
    };

    // The object's position at ev.t
    let pos_at_evt = e0.r + v * (ev.t - e0.t);

    // The object's *relative* position at ev.t
    let relpos_at_evt = pos_at_evt - ev.r;
    let relpos_at_evt = match relpos_at_evt.as_nonzero() {
        None => {
            // The object moved exactly through the target event; this is the only point of intersection with the lightcone
            return Some(*ev);
        }
        Some(relpos_at_evt) => relpos_at_evt,
    };

    let x = relpos_at_evt.dot(&v.unit());
    let y = (relpos_at_evt.norm2() - x * x).sqrt();
    let (vvec, v) = (v, v.norm());
    let sqrt = (-v * v * y * y + x * x + y * y).sqrt();
    let vx = v * x;
    let denom = 1.0 - v * v;
    let t1 = (vx - sqrt) / denom;
    let t2 = (vx + sqrt) / denom;
    let rel_t = t1.min(t2);
    let abs_t = ev.t + rel_t;
    if abs_t < e0.t || abs_t >= ef.t {
        return None;
    }
    Some(Event {
        t: abs_t,
        r: e0.r + vvec * (abs_t - e0.t),
    })
}

#[cfg(test)]
mod tests {

    use crate::*;
    fn assert_events_close(a: Event, b: Event) {
        assert!((a.t - b.t).abs() < 1e-6, "{} != {}", a, b);
        assert!((a.r.x - b.r.x).abs() < 1e-6, "{} != {}", a, b);
        assert!((a.r.y - b.r.y).abs() < 1e-6, "{} != {}", a, b);
    }

    mod trajectory_interpolate_on_past_lightcone {
        use super::*;

        #[test]
        fn smoke_stationary() {
            let expected = Event::new(100.0, 100.0, 100.0);
            let trajectory = Trajectory::new(expected, vec![]);
            let ev = expected + Interval::new(13.0, 13.0, 0.0);
            assert_events_close(trajectory.interpolate_on_past_lightcone(&ev), expected);
        }

        #[test]
        fn regression_0() {
            let trajectory = Trajectory::new(Event::new(0.0, 0.0, 0.0), vec![]);
            let ev = Event::new(0.83313077688217163, 0.0, 0.0);
            trajectory.interpolate_on_past_lightcone(&ev);
        }

        #[test]
        fn extrapolates_as_stationary_back_from_first_snapshot() {
            let expected = Event::new(100.0, 100.0, 100.0);
            let trajectory = Trajectory::new(
                expected + Interval::new(40.0, 0.0, 0.0),
                vec![expected + Interval::new(42.0, 1.0, 0.0)],
            );
            let ev = expected + Interval::new(13.0, 13.0, 0.0);
            assert_events_close(trajectory.interpolate_on_past_lightcone(&ev), expected);
        }

        #[test]
        fn interpolates_between_snapshots() {
            let expected = Event::new(100.0, 100.0, 100.0);
            let trajectory = Trajectory::new(
                expected + Interval::new(-10.0, -5.0, 0.0),
                vec![expected + Interval::new(10.0, 5.0, 0.0)],
            );
            let ev = expected + Interval::new(13.0, 13.0, 0.0);
            assert_events_close(trajectory.interpolate_on_past_lightcone(&ev), expected);
        }

        #[test]
        fn extrapolates_last_velocity_forward_from_last_snapshot() {
            let expected = Event::new(100.0, 100.0, 100.0);
            let trajectory = Trajectory::new(
                expected + Interval::new(-40.0, -20.0, 0.0),
                vec![expected + Interval::new(-38.0, -19.0, 0.0)],
            );
            let ev = expected + Interval::new(13.0, 13.0, 0.0);
            assert_events_close(trajectory.interpolate_on_past_lightcone(&ev), expected);
        }
    }

    mod interpolate_on_past_lightcone {
        use crate::*;

        fn assert_close(a: Option<Event>, b: Option<Event>) {
            match (a, b) {
                (Some(a), Some(b)) => super::assert_events_close(a, b),
                (None, None) => (),
                _ => panic!("Expected {:?} = {:?}", a, b),
            }
        }

        #[test]
        fn smoke_stationary() {
            let expected = Event::new(100.0, 100.0, 100.0);
            let ev = expected + Interval::new(13.0, 13.0, 0.0);
            let e0 = expected + Interval::new(-5.0, 0.0, 0.0);
            let ef = expected + Interval::new(5.0, 0.0, 0.0);
            assert_close(interpolate_on_lightcone(&ev, (&e0, &ef)), Some(expected));
        }

        #[test]
        fn e0_if_intersection_is_e0() {
            let expected = Event::new(100.0, 100.0, 100.0);
            let ev = expected + Interval::new(13.0, 13.0, 0.0);
            let e0 = expected;
            let ef = expected + Interval::new(10.0, 2.0, 0.0);
            assert_close(interpolate_on_lightcone(&ev, (&e0, &ef)), Some(expected));
        }

        #[test]
        fn smoke_moving_collinear() {
            let expected = Event::new(100.0, 100.0, 100.0);
            let ev = expected + Interval::new(13.0, 13.0, 0.0);
            let e0 = expected + Interval::new(-5.0, -1.0, 0.0);
            let ef = expected + Interval::new(5.0, 1.0, 0.0);
            // so at (ev.t - 5.0) it should be at (ev.r.x + 5.0) i.e. on ev's past lightcone
            assert_close(interpolate_on_lightcone(&ev, (&e0, &ef)), Some(expected));
        }

        #[test]
        fn smoke_moving_skew() {
            let expected = Event::new(100.0, 100.0, 100.0);
            let ev = expected + Interval::new(5.0, 3.0, 4.0);
            let e0 = expected + Interval::new(-5.0, -1.0, -1.0);
            let ef = expected + Interval::new(5.0, 1.0, 1.0);
            // so at (ev.t - 5.0) it should be at (ev.r.x + 5.0) i.e. on ev's past lightcone
            assert_close(interpolate_on_lightcone(&ev, (&e0, &ef)), Some(expected));
        }

        #[test]
        fn none_if_past_lightcone_intersection_not_between_e0_and_ef() {
            let ev = Event::new(100.0, 100.0, 100.0);
            let e0 = ev + Interval::new(20.0, 0.0, 0.0);
            let ef = ev + Interval::new(30.0, 0.0, 0.0);
            assert_close(interpolate_on_lightcone(&ev, (&e0, &ef)), None);
        }

        #[test]
        fn none_if_superluminal() {
            let ev = Event::new(100.0, 100.0, 100.0);
            let e0 = Event::new(ev.t - 10.0, ev.r.x - 25.0, ev.r.y);
            let ef = Event::new(ev.t + 10.0, ev.r.x + 25.0, ev.r.y);
            assert_close(interpolate_on_lightcone(&ev, (&e0, &ef)), None);
        }
    }
}

use bevy::prelude::*;

const PX_PER_DIST_UNIT: f32 = 60.0;
const SEC_PER_TIME_UNIT: f32 = 1.0;
const PLAYER_SPEED: f64 = 0.7;

#[derive(Component)]
struct Player {
    position: Point,
    time: f64,
}

#[derive(Component)]
struct FieldElement {
    trajectory: Trajectory,
}

#[derive(Component)]
struct ClockLongHand;

#[derive(Component)]
struct ClockShortHand;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_systems(Update, (move_player, update_field_clock_hands))
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.spawn(Camera2dBundle::default());

    let field = (-10..=10)
        .flat_map(|x| {
            (-10..=10).map(move |y| Trajectory::new(Event::new(0.0, x as f64, y as f64), vec![]))
        })
        .collect::<Vec<_>>();

    // Create clock hand meshes with pivot at the base (not center)
    let long_hand_length = PX_PER_DIST_UNIT / 3.0;
    let short_hand_length = PX_PER_DIST_UNIT / 5.0;
    let hand_width = PX_PER_DIST_UNIT / 30.0;

    // Create rectangle mesh with pivot at bottom instead of center
    fn create_hand_mesh(width: f32, height: f32) -> Mesh {
        let hw = width / 2.0;
        Mesh::new(
            bevy::render::mesh::PrimitiveTopology::TriangleList,
            bevy::render::render_asset::RenderAssetUsages::default(),
        )
        .with_inserted_attribute(
            Mesh::ATTRIBUTE_POSITION,
            vec![
                [-hw, 0.0, 0.0],    // bottom left
                [hw, 0.0, 0.0],     // bottom right
                [hw, height, 0.0],  // top right
                [-hw, height, 0.0], // top left
            ],
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 0.0, 1.0]; 4])
        .with_inserted_attribute(
            Mesh::ATTRIBUTE_UV_0,
            vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
        )
        .with_inserted_indices(bevy::render::mesh::Indices::U32(vec![0, 1, 2, 0, 2, 3]))
    }

    let long_hand_mesh = meshes.add(create_hand_mesh(hand_width, long_hand_length));
    let short_hand_mesh = meshes.add(create_hand_mesh(hand_width, short_hand_length));
    let hand_material = materials.add(Color::srgb(0.9, 0.9, 0.9));

    for trajectory in field {
        let pos = trajectory.first().r;
        let clock_pos = Vec3::new(
            pos.x as f32 * PX_PER_DIST_UNIT,
            pos.y as f32 * PX_PER_DIST_UNIT,
            0.0,
        );

        commands
            .spawn((
                FieldElement { trajectory },
                SpatialBundle {
                    transform: Transform::from_translation(clock_pos),
                    ..default()
                },
            ))
            .with_children(|parent| {
                parent.spawn((
                    ClockLongHand,
                    ColorMesh2dBundle {
                        mesh: long_hand_mesh.clone().into(),
                        material: hand_material.clone(),
                        transform: Transform::from_xyz(0.0, 0.0, 0.1),
                        ..default()
                    },
                ));

                parent.spawn((
                    ClockShortHand,
                    ColorMesh2dBundle {
                        mesh: short_hand_mesh.clone().into(),
                        material: hand_material.clone(),
                        transform: Transform::from_xyz(0.0, 0.0, 0.2),
                        ..default()
                    },
                ));
            });
    }

    let circle_mesh = meshes.add(Circle::new(1.0));
    let red_material = materials.add(Color::srgb(0.8, 0.2, 0.2));
    commands.spawn((
        Player {
            position: Point::new(0.0, 0.0),
            time: 0.0,
        },
        ColorMesh2dBundle {
            mesh: circle_mesh.into(),
            material: red_material,
            transform: Transform::from_xyz(0.0, 0.0, 1.0).with_scale(Vec3::splat(8.0)),
            ..default()
        },
    ));
}

fn move_player(
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut query: Query<(&mut Transform, &mut Player)>,
) {
    let (mut transform, mut player) = query.single_mut();

    let dt_sec = time.delta_seconds();
    let dt = (dt_sec / SEC_PER_TIME_UNIT) as f64;
    let speed = PLAYER_SPEED;

    let mut dx = 0.0;
    let mut dy = 0.0;

    if keyboard.pressed(KeyCode::ArrowLeft) {
        dx -= speed * dt;
    }
    if keyboard.pressed(KeyCode::ArrowRight) {
        dx += speed * dt;
    }
    if keyboard.pressed(KeyCode::ArrowUp) {
        dy += speed * dt;
    }
    if keyboard.pressed(KeyCode::ArrowDown) {
        dy -= speed * dt;
    }

    player.position.x += dx;
    player.position.y += dy;
    player.time += dt;

    transform.translation.x = player.position.x as f32 * PX_PER_DIST_UNIT;
    transform.translation.y = player.position.y as f32 * PX_PER_DIST_UNIT;
}

fn update_field_clock_hands(
    player_query: Query<&Player>,
    field_query: Query<(&FieldElement, &Children)>,
    mut long_hand_query: Query<&mut Transform, (With<ClockLongHand>, Without<ClockShortHand>)>,
    mut short_hand_query: Query<&mut Transform, With<ClockShortHand>>,
) {
    let player = player_query.single();
    let player_event = Event::new(player.time, player.position.x, player.position.y);

    for (field_element, children) in field_query.iter() {
        let event_on_lightcone = field_element
            .trajectory
            .interpolate_on_past_lightcone(&player_event);
        let time = event_on_lightcone.t;

        // Long hand: one rotation per 10 time units
        let long_angle = (time / 10.0 * std::f64::consts::TAU) as f32;
        // Short hand: one rotation per 100 time units
        let short_angle = (time / 100.0 * std::f64::consts::TAU) as f32;

        for &child in children.iter() {
            if let Ok(mut transform) = long_hand_query.get_mut(child) {
                transform.rotation = Quat::from_rotation_z(-long_angle);
            }
            if let Ok(mut transform) = short_hand_query.get_mut(child) {
                transform.rotation = Quat::from_rotation_z(-short_angle);
            }
        }
    }
}
