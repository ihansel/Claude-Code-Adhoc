//! The machinery of a place: what a stage can have besides a floor and trouble
//! on it. A gate with the sea behind it, a deck on ropes, a train with brakes.
//!
//! A device is a row of functions, and [`DEVICES`] is all of them, in the order
//! in which they take their turn. The rest of the engine goes through the table
//! and knows none of them by name; whatever a device has no use for it leaves
//! out. A game with devices of its own hands a longer table to
//! [`GameData::with`](crate::data::GameData::with).

use crate::data::*;
use crate::sim::*;
use std::rc::Rc;
use std::any::Any;
use std::fmt::Debug;

/// One mechanism, and where it takes part.
#[derive(Clone, Copy, Debug)]
pub struct Device {
    pub name: &'static str,
    /// Whether a stage has one. If not, nothing below is asked.
    pub on: fn(&Stage) -> bool,
    /// What is wrong with what the stage says about it, if anything is.
    pub check: fn(&Stage, &GameData) -> Result<(), String>,
    /// Puts it on the stage, before the first tick; and again when somebody has
    /// been at the stage, if it is there now or was before.
    pub setup: fn(&mut World),
    /// Begins every tick, even one in which everybody holds their breath: what
    /// is drawn between two ticks remembers here where it was.
    pub latch: fn(&mut World),
    /// Its turn, once everybody has moved and the director has spoken. What it
    /// does to people it does here.
    pub step: fn(&mut World),
    /// A cue has been raised, by somebody or by nobody (0).
    pub cue: fn(&mut World, &str, u32),
    /// Somebody has come down on the floor: where along the street, and how hard.
    pub thud: fn(&mut World, f32, f32),
    /// Somebody with their wits about them, standing where this one stands, would
    /// be off the floor in a moment. For whoever plays by rules.
    pub leap: fn(&World, &Actor) -> bool,
    /// It has the street to itself just now, and no other should begin.
    pub busy: fn(&World) -> bool,
}
impl Device {
    /// One that does nothing, to begin from.
    pub const NONE: Device = Device { name: "", on: |_| true, check: |_, _| Ok(()), setup: |_| {}, latch: |_| {}, step: |_| {}, cue: |_, _, _| {}, thud: |_, _, _| {}, leap: |_, _| false, busy: |_| false };
}

/// Those the engine comes with. The order is the order of a tick.
pub static DEVICES: &[Device] = &[
    crate::belts::DEVICE,
    crate::tether::DEVICE,
    crate::wreck::DEVICE,
    crate::house::TRAIN,
    crate::house::HOUSE,
    crate::sluice::DEVICE,
    crate::hoist::DEVICE,
    crate::sling::DEVICE,
];

impl World {
    /// Every device this stage has, one after the other.
    fn each(&mut self, f: impl Fn(&Device, &mut World)) {
        let data = self.data.clone();
        for d in &data.devices {
            if (d.on)(&self.run.def) {
                f(d, self);
            }
        }
    }
    fn has(&self, f: impl Fn(&Device) -> bool) -> bool {
        self.data.devices.iter().any(|d| (d.on)(&self.run.def) && f(d))
    }
    pub(crate) fn fit(&mut self) {
        self.each(|d, w| (d.setup)(w));
    }
    /// Lays a stage under whoever is here, instead of the one they stand on.
    pub fn restage(&mut self, mut def: Stage) {
        def.settle(&self.data.hazards);
        let was = std::mem::replace(&mut self.run.def, Rc::new(def));
        let data = self.data.clone();
        for d in &data.devices {
            if (d.on)(&was) || (d.on)(&self.run.def) {
                (d.setup)(self);
            }
        }
    }
    pub(crate) fn latch(&mut self) {
        self.run.held = true;
        self.each(|d, w| (d.latch)(w));
    }
    pub(crate) fn devices(&mut self) {
        self.run.held = false;
        self.each(|d, w| (d.step)(w));
    }
    pub(crate) fn heard(&mut self, f: &str, by: u32) {
        self.each(|d, w| (d.cue)(w, f, by));
    }
    /// Something heavy came down on the floor.
    pub(crate) fn rock(&mut self, x: f32, hard: f32) {
        self.each(|d, w| (d.thud)(w, x, hard));
    }
    /// Whether this stage has a device, by name: for whoever draws it.
    pub fn fitted(&self, name: &str) -> bool {
        self.has(|d| d.name == name)
    }
    /// Whether now is the moment to be off the floor, for whoever stands here.
    pub fn leap(&self, a: &Actor) -> bool {
        self.has(|d| (d.leap)(self, a))
    }
    /// Whether any device but this one has the street to itself.
    pub(crate) fn busy(&self, but: &str) -> bool {
        self.has(|d| d.name != but && (d.busy)(self))
    }
}

/// What a device keeps. Anything that can be copied and printed will do: a world
/// is copied whole, and compared by what it prints.
trait Keep: Any + Debug {
    fn twin(&self) -> Box<dyn Keep>;
    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
}
impl<T: Any + Clone + Debug> Keep for T {
    fn twin(&self) -> Box<dyn Keep> {
        Box::new(self.clone())
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// Room for what devices keep that have no field of their own in
/// [`Run`](crate::stage::Run): one of each type.
#[derive(Debug, Default)]
pub struct Shelf(Vec<Box<dyn Keep>>);
impl Clone for Shelf {
    fn clone(&self) -> Self {
        Shelf(self.0.iter().map(|k| (**k).twin()).collect())
    }
}
impl Shelf {
    pub fn put<T: Any + Clone + Debug>(&mut self, t: T) {
        self.0.retain(|k| !(**k).as_any().is::<T>());
        self.0.push(Box::new(t));
    }
    pub fn get<T: Any>(&self) -> Option<&T> {
        self.0.iter().find_map(|k| (**k).as_any().downcast_ref())
    }
    pub fn get_mut<T: Any>(&mut self) -> Option<&mut T> {
        self.0.iter_mut().find_map(|k| (**k).as_any_mut().downcast_mut())
    }
}

impl Stage {
    /// What a stage says about a device that has no field of its own here:
    /// `"devices": {"<name>": {...}}`.
    pub fn device<T: for<'a> Deserialize<'a>>(&self, name: &str) -> Result<T, String> {
        let v = self.devices.get(name).cloned().unwrap_or(Value::Object(Default::default()));
        serde_json::from_value(v).map_err(|e| format!("{name}: {e}"))
    }
}
