//! The keys in force: two slots per action, a key held by one slot of the whole table at most.

use std::cell::RefCell;

use super::action::Action;
use super::binding::Binding;

/// The two slots of an action, "Key" and "Other key".
type Slots = [Option<Binding>; 2];

/// Who holds a key: the slot of an action, and whether it holds the key only as the Shift
/// variant it derives from its own (the cursor keys, Enter; see `Action::derives_shift`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Taken {
    pub action: Action,
    pub slot: usize,
    pub derived: bool,
}

/// The keys the actions come with, in `Action::ALL` order.
const DEFAULTS: [Slots; Action::ALL.len()] = {
    let mut table = [[None; 2]; Action::ALL.len()];
    let mut index = 0;
    while index < table.len() {
        table[index] = Action::ALL[index].default_keys();
        index += 1;
    }
    table
};

thread_local! {
    /// The keys in force, in `Action::ALL` order: the defaults until one is changed. The window
    /// and the page's key listener (`web_keys.rs`) run on one thread and read this one table,
    /// so a changed key is both acted on and taken back from the browser. Each thread has its
    /// own, which keeps tests apart.
    static TABLE: RefCell<[Slots; Action::ALL.len()]> = const { RefCell::new(DEFAULTS) };
}

/// The keys of `action` in force.
pub(super) fn keys(action: Action) -> Slots {
    TABLE.with_borrow(|table| table[action as usize])
}

fn set(action: Action, slot: usize, binding: Option<Binding>) {
    TABLE.with_borrow_mut(|table| table[action as usize][slot] = binding);
}

/// The slot that holds `binding`, as such or as the Shift variant of a derived key.
pub fn holder(binding: Binding) -> Option<Taken> {
    let direct = Action::ALL.into_iter().find_map(|action| {
        let slot = keys(action).iter().position(|key| *key == Some(binding))?;
        Some(Taken {
            action,
            slot,
            derived: false,
        })
    });
    direct.or_else(|| {
        Action::ALL
            .into_iter()
            .filter(|action| action.derives_shift())
            .find_map(|action| {
                let slot = keys(action)
                    .iter()
                    .position(|key| key.and_then(Binding::shifted) == Some(binding))?;
                Some(Taken {
                    action,
                    slot,
                    derived: true,
                })
            })
    })
}

/// The slots in the way of putting `binding` in `slot` of `action`: the one that holds it and,
/// for an action that derives its Shift variant, the one that holds that variant. Not the slot
/// itself.
pub fn in_the_way(action: Action, slot: usize, binding: Binding) -> Vec<Taken> {
    let mut found = Vec::new();
    let candidates = [
        Some(binding),
        binding.shifted().filter(|_| action.derives_shift()),
    ];
    for candidate in candidates.into_iter().flatten() {
        if let Some(taken) = holder(candidate)
            && !(taken.action == action && taken.slot == slot)
            && !found.contains(&taken)
        {
            found.push(taken);
        }
    }
    found
}

/// Gives the slot `slot` (0 or 1) of `action` the key `binding`, or empties it. A key another
/// slot holds is refused, and that slot is returned.
pub fn assign(action: Action, slot: usize, binding: Option<Binding>) -> Result<(), Taken> {
    if let Some(binding) = binding
        && let Some(taken) = in_the_way(action, slot, binding).first()
    {
        return Err(*taken);
    }
    set(action, slot, binding);
    Ok(())
}

/// Gives the slot `slot` of `action` the key `binding` and empties the slots that held it:
/// "use it here". The other action stays without that key.
pub fn take(action: Action, slot: usize, binding: Binding) {
    for taken in in_the_way(action, slot, binding) {
        set(taken.action, taken.slot, None);
    }
    set(action, slot, Some(binding));
}

/// Gives `action` the keys it comes with. A default key that another action holds now stays
/// with that action, and the slot is left empty.
pub fn reset(action: Action) {
    // Both slots are emptied first: a swapped pair would otherwise be in the way of itself.
    for slot in 0..2 {
        set(action, slot, None);
    }
    for (slot, key) in action.default_keys().into_iter().enumerate() {
        if let Some(key) = key
            && in_the_way(action, slot, key).is_empty()
        {
            set(action, slot, Some(key));
        }
    }
}

/// Gives every action the keys it comes with.
pub fn reset_bindings() {
    TABLE.with_borrow_mut(|table| *table = DEFAULTS);
}

/// Whether `action` has the keys it comes with.
pub fn is_default(action: Action) -> bool {
    keys(action) == action.default_keys()
}

/// The actions whose keys differ from the ones they come with, as stored in the preferences.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Overrides(pub Vec<(Action, [Option<Binding>; 2])>);

/// The actions whose keys are not the ones they come with, in `Action::ALL` order.
pub fn overrides() -> Overrides {
    Overrides(
        Action::ALL
            .into_iter()
            .filter(|action| !is_default(*action))
            .map(|action| (action, keys(action)))
            .collect(),
    )
}

/// Puts the table in the state `overrides` describe: the defaults, then each line in order. A
/// line with a key another action holds is skipped (its action keeps the keys it comes with
/// where free), so that the table never holds a key twice.
pub fn apply(overrides: &Overrides) {
    reset_bindings();
    // Emptied first, so that two actions that swapped their keys can both be given them.
    for (action, _) in &overrides.0 {
        for slot in 0..2 {
            set(*action, slot, None);
        }
    }
    for (action, slots) in &overrides.0 {
        let fits = slots
            .iter()
            .enumerate()
            .all(|(slot, binding)| assign(*action, slot, *binding).is_ok());
        if !fits {
            reset(*action);
        }
    }
}
