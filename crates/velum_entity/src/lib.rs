//! Entity system of Velum

use std::{
    any::{Any, TypeId, type_name},
    collections::HashMap,
    fmt,
    hash::Hash,
    mem,
};

use nonmax::NonMaxU32;

#[doc(hidden)]
pub use velum_entity_macros as __macros_private;

/// Convenience macro to create an [`Entity`].
///
/// # Example
///
/// ```
/// # use velum_entity::entity;
/// entity! {
///     /// Hello world!
///     pub struct MyEntity {
///         pub age: u32,
///         pub name: String,
///         const ZERO = 0,
///     }
/// }
/// ```
#[macro_export]
macro_rules! entity {
    ($($tt:tt)*) => {::velum_entity_macros::entity!( $($tt)* );};
}

/// Index of an entity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EntityIndex(NonMaxU32);

impl EntityIndex {
    /// Get the index as a `u32`.
    pub fn as_u32(self) -> u32 {
        self.0.get()
    }

    /// Get the index as a `usize`.
    pub fn as_usize(self) -> usize {
        self.0.get() as usize
    }
}

impl fmt::Display for EntityIndex {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl From<usize> for EntityIndex {
    #[track_caller]
    fn from(value: usize) -> Self {
        EntityIndex(NonMaxU32::new(value as u32).expect("invalid id"))
    }
}

/// Generation of an entity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EntityGeneration(u32);

impl EntityGeneration {
    pub fn increment(&mut self) {
        self.0 = self.0.wrapping_add(1);
    }
}

impl fmt::Display for EntityGeneration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl From<u32> for EntityGeneration {
    fn from(value: u32) -> Self {
        EntityGeneration(value)
    }
}

/// Raw entity slot, index + generation.
#[derive(Debug, Clone, Copy, Eq, Hash)]
pub struct RawSlot {
    index: EntityIndex,
    generation: EntityGeneration,
}

impl RawSlot {
    /// Create a new raw slot with the given index and at the first generation.
    pub const fn new(idx: u32) -> RawSlot {
        RawSlot {
            index: EntityIndex(NonMaxU32::new(idx).unwrap()),
            generation: EntityGeneration(0),
        }
    }
}

/// A unique tiny identifier, that implements `Copy`, is 8 bytes long so it can
/// fit in a 64 bit register.
///
/// And `Option</* an entity*/>` is guaranteed to have the same layout as the
/// entity.
pub trait Entity: fmt::Debug + Copy + PartialEq + Eq + Hash + 'static {
    /// The stored data of the entity.
    type Value;

    /// Create a new entity with the provided raw slot.
    fn new(slot: RawSlot) -> Self;

    /// Get the inner raw slot.
    fn raw(&self) -> RawSlot;

    /// Returns the type id of this entity.
    fn type_id() -> TypeId {
        TypeId::of::<Self>()
    }
}

impl PartialEq for RawSlot {
    fn eq(&self, other: &Self) -> bool {
        self.to_bits().eq(&other.to_bits())
    }
}

impl PartialOrd for RawSlot {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for RawSlot {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.to_bits().cmp(&other.to_bits())
    }
}

impl fmt::Display for RawSlot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}v{}", self.index, self.generation)
    }
}

const _: () = {
    assert!(std::mem::size_of::<RawSlot>() == 8);
    assert!(std::mem::size_of::<Option<RawSlot>>() == 8);
};

impl RawSlot {
    /// Convert the entity to a u64, used to make quick comparison.
    pub fn to_bits(self) -> u64 {
        // SAFETY: the same size, idx and gen are integers so it's POD
        unsafe { mem::transmute(self) }
    }
}

/// A generational arena for entities, `O(1)` insert, lookup and remove.
#[derive(Debug)]
pub struct Store<E: Entity> {
    entries: Vec<Entry<E::Value>>,
    free: Vec<EntityIndex>,
    len: u32,
}

impl<E: Entity> Store<E> {
    /// Create a new entity arena.
    pub fn new() -> Store<E> {
        Store {
            entries: Vec::new(),
            free: Vec::new(),
            len: 0,
        }
    }

    /// Insert a new value and returns a entity, `O(1)` amortised.
    pub fn insert(&mut self, value: E::Value) -> E {
        self.insert_with_state(EntryState::Occupied(value))
    }

    fn insert_with_state(&mut self, new_state: EntryState<E::Value>) -> E {
        debug_assert!(!new_state.is_vacant());

        if let Some(index) = self.free.pop() {
            let entry = &mut self.entries[index.as_usize()];

            // generation was already incremented on the previous remove()
            entry.state = new_state;

            self.len += 1;

            E::new(RawSlot {
                index,
                generation: entry.generation.into(),
            })
        } else {
            let index = self.entries.len().into();

            let generation = 0.into();

            self.entries.push(Entry {
                state: new_state,
                generation,
            });
            self.len += 1;

            E::new(RawSlot { index, generation })
        }
    }

    /// Removes the `entity` and returns the value if any.
    pub fn remove(&mut self, entity: E) -> Option<E::Value> {
        let raw = entity.raw();
        let entry = self.entries.get_mut(raw.index.as_usize())?;

        if entry.generation != raw.generation {
            return None;
        }

        let old = mem::replace(&mut entry.state, EntryState::Vacant);
        entry.generation.increment();

        self.free.push(raw.index);
        self.len -= 1;

        match old {
            EntryState::Occupied(val) => Some(val),
            _ => None,
        }
    }

    /// Get a reference to the value of the entity if valid.
    pub fn get(&self, entity: E) -> Option<&E::Value> {
        let raw = entity.raw();
        let entry = self.entries.get(raw.index.as_usize())?;

        match &entry.state {
            EntryState::Occupied(val) if entry.generation == raw.generation => Some(val),
            EntryState::Vacant | EntryState::Occupied(_) => None,
        }
    }

    /// Get a mutable reference to the value of the entity if valid.
    pub fn get_mut(&mut self, entity: E) -> Option<&mut E::Value> {
        let raw = entity.raw();
        let entry = self.entries.get_mut(raw.index.as_usize())?;

        match &mut entry.state {
            EntryState::Occupied(val) if entry.generation == raw.generation => Some(val),
            EntryState::Vacant | EntryState::Occupied(_) => None,
        }
    }

    /// Returns true if the given entity is contained in this store.
    pub fn contains(&self, entity: E) -> bool {
        self.get(entity).is_some()
    }

    /// Get the number of valid entity stored.
    pub fn len(&self) -> usize {
        self.len as usize
    }

    /// Returns true if empty.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Get an iterator over all the valid entities.
    pub fn iter(&self) -> impl Iterator<Item = (E, &E::Value)> {
        self.entries.iter().enumerate().filter_map(|(idx, entry)| {
            if let EntryState::Occupied(val) = &entry.state {
                Some((
                    E::new(RawSlot {
                        index: idx.into(),
                        generation: entry.generation,
                    }),
                    val,
                ))
            } else {
                None
            }
        })
    }

    /// Mutable [`Store::iter()`].
    pub fn iter_mut(&mut self) -> impl Iterator<Item = (E, &mut E::Value)> {
        self.entries
            .iter_mut()
            .enumerate()
            .filter_map(|(idx, entry)| {
                if let EntryState::Occupied(val) = &mut entry.state {
                    Some((
                        E::new(RawSlot {
                            index: idx.into(),
                            generation: entry.generation,
                        }),
                        val,
                    ))
                } else {
                    None
                }
            })
    }

    /// Clear the store without re-creating the underlying `Vec`s.
    pub fn clear(&mut self) {
        self.entries.clear();
        self.free.clear();
        self.len = 0;
    }
}

struct Entry<T> {
    state: EntryState<T>,
    generation: EntityGeneration,
}

impl<T> fmt::Debug for Entry<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Entry")
            .field("state", &self.state.as_str())
            .field("generation", &self.generation)
            .finish()
    }
}

enum EntryState<T> {
    Occupied(T),
    Vacant,
}

impl<T> EntryState<T> {
    fn as_str(&self) -> &'static str {
        match self {
            EntryState::Occupied(_) => "occupied",
            EntryState::Vacant => "vacant",
        }
    }

    /// Returns `true` if the entry state is [`Vacant`].
    ///
    /// [`Vacant`]: EntryState::Vacant
    #[must_use]
    fn is_vacant(&self) -> bool {
        matches!(self, Self::Vacant)
    }
}

/// An opaque representation of a `Store<T>`, it isn't aware of the entity type
/// to be dyn-dispatchable.
pub trait OpaqueStore: Any + private::Sealed {
    /// Returns the count of valid entities that is currently stored in this
    /// store.
    fn len(&self) -> usize;

    /// The size of [`Entity::Value`].
    fn value_size(&self) -> usize;

    /// Get the name of the entity.
    ///
    /// *By default it's the entity's type name.*
    fn entity_name(&self) -> &'static str;
}

mod private {
    use crate::{Entity, Store};

    pub trait Sealed {}

    impl<E: Entity> Sealed for Store<E> {}
}

impl<E: Entity> OpaqueStore for Store<E> {
    fn len(&self) -> usize {
        self.len()
    }

    fn value_size(&self) -> usize {
        mem::size_of::<E::Value>()
    }

    fn entity_name(&self) -> &'static str {
        type_name::<E>()
    }
}

/// Storage for any `Entity`.
pub struct Entities {
    /// Entity type id -> store
    stores: HashMap<TypeId, Box<dyn OpaqueStore>>,
}

impl Entities {
    /// Create a new empty `Entities`.
    pub fn new() -> Entities {
        Entities {
            stores: HashMap::new(),
        }
    }

    /// Register an entity in this store.
    pub fn register_entity<E: Entity>(&mut self) {
        self.stores
            .entry(E::type_id())
            .or_insert_with(|| Box::new(Store::<E>::new()));
    }

    /// Get a reference to the store of the given entity, creates it if it
    /// doesn't exist.
    pub fn store<E: Entity>(&mut self) -> &mut Store<E> {
        (self
            .stores
            .entry(E::type_id())
            .or_insert_with(|| Box::new(Store::<E>::new()))
            .as_mut() as &mut dyn Any)
            .downcast_mut::<Store<E>>()
            .expect("Must always be a `TypedStore<E>`")
    }

    /// Like [`Entities::store`] but immutable, and also it will not create the
    /// store if it doesn't exist.
    pub fn store_ref<E: Entity>(&self) -> &Store<E> {
        (self
            .stores
            .get(&E::type_id())
            .expect("Store doesn't exist")
            .as_ref() as &dyn Any)
            .downcast_ref::<Store<E>>()
            .expect("Must always be a `TypedStore<E>`")
    }

    /// Spawn a new entity and returns it.
    pub fn spawn<E: Entity>(&mut self, value: E::Value) -> E {
        self.store().insert(value)
    }

    /// Removes an entity from the store.
    pub fn remove<E: Entity>(&mut self, entity: E) -> Option<E::Value> {
        self.store().remove(entity)
    }

    /// Get a reference to an entity's value.
    ///
    /// # Note
    ///
    /// **Will not create the store if it doesn't already exist, it will panic,
    /// unlike `get_mut`.**
    pub fn get<E: Entity>(&self, entity: E) -> Option<&E::Value> {
        self.store_ref().get(entity)
    }

    /// Mutable [`Entities::get()`], see the documentation.
    pub fn get_mut<E: Entity>(&mut self, entity: E) -> Option<&mut E::Value> {
        self.store().get_mut(entity)
    }

    /// Returns `true` if the store for this entity exist and if the provided
    /// entity is stored in it.
    pub fn contains<E: Entity>(&self, entity: E) -> bool {
        self.store_ref().contains(entity)
    }

    /// Iterator over all the stores.
    pub fn store_iter(&self) -> impl Iterator<Item = &dyn OpaqueStore> {
        self.stores.iter().map(|(_, s)| s.as_ref())
    }

    /// Mutable [`Entities::store_iter()`].
    pub fn store_iter_mut(&mut self) -> impl Iterator<Item = &mut dyn OpaqueStore> {
        self.stores.iter_mut().map(|(_, s)| s.as_mut())
    }

    /// Get the total number of spawned entities.
    pub fn entities_count(&self) -> usize {
        self.store_iter().map(|store| store.len()).sum()
    }

    /// Get the total size of all the allocated entities.
    pub fn entities_size(&self) -> usize {
        self.store_iter()
            .map(|store| store.value_size() * store.len())
            .sum()
    }

    /// Get an iterator over all the valid entities.
    ///
    /// # Note
    ///
    /// **Will not create the store if it doesn't already exist, it will panic,
    /// unlike `iter_mut`.**
    pub fn iter<E: Entity>(&self) -> impl Iterator<Item = (E, &E::Value)> {
        self.store_ref().iter()
    }

    /// Mutable [`Entities::iter()`].
    pub fn iter_mut<E: Entity>(&mut self) -> impl Iterator<Item = (E, &mut E::Value)> {
        self.store().iter_mut()
    }
}
