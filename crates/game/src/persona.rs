//! Who each seat's player is at a session's start (`sim::persona`): the
//! character made in character creation for the first seat, else the
//! default the host gives each seat. The player portraits and the body each
//! gives a class are `session::portraits`.

use session::portraits::Portraits;
use sim::creation::Creation;
use sim::levels::Choices;
use sim::{Seat, SimWorld};
use ui::intent::CharacterDesc;
use vfs::resolver::Resolver;

/// What `made` asks the sim to make of `seat`'s player.
pub fn creation(portraits: &Portraits, seat: Seat, made: &CharacterDesc) -> Option<Creation> {
    Some(Creation {
        persona: portraits.persona(seat, &made.portrait, made.class, &made.name)?,
        abilities: made.abilities,
        choices: Choices {
            class: made.class,
            ability: None,
            skills: made.skills,
            feats: made.feats.clone(),
            powers: Vec::new(),
        },
    })
}

/// The character the first seat plays as, when one was made.
#[derive(Debug, Clone, Copy)]
pub enum Made<'a> {
    /// Character creation's.
    Desc(&'a CharacterDesc),
    /// Quick creation's by hand (`kjk play --made`): a class
    /// (`classes.2da` row), a player portrait, a name; the class's
    /// recommended scores and skills.
    Quick {
        class: u8,
        portrait: &'a str,
        name: &'a str,
    },
}

/// Quick creation of `class`: its recommended scores, and the skills the
/// game picks for its first level (`Classes::auto`).
fn quick(
    world: &SimWorld,
    resolver: &Resolver,
    (class, portrait, name): (u8, &str, &str),
) -> Result<CharacterDesc, String> {
    let table = resolver
        .two_da("classes")
        .ok_or("classes.2da: not found or unreadable")?;
    let row = usize::from(class);
    let abilities = session::classes::recommended(&table, row);
    // A level without classes (the course) takes the persona only.
    let skills = classes(world)
        .and_then(|classes| {
            let unmade = sim::creation::unmade_of(classes, class, abilities, 0);
            classes.auto(&unmade, &Vec::new(), class, 0)
        })
        .map_or([0; 8], |picks| picks.skills);
    Ok(CharacterDesc {
        class,
        female: false,
        portrait: portrait.to_string(),
        abilities,
        skills,
        name: name.to_string(),
        feats: Vec::new(),
        head: test_head(portrait),
    })
}

/// For a test, `KJK_PLAY_OUR_HEAD=1` gives the quick character our head at
/// the head data's own values, in the hair colour `KJK_HEAD_HAIR_COLOUR`
/// when it is set, with the look `KJK_PLAY_LOOK` keeps ("id=value" pairs
/// separated by commas, as a head record stores the designer's rows, e.g.
/// `look.complexion=9,look.skin_colour=0.8`) when it is set, and the
/// portrait `KJK_PORTRAIT` ("expression,pose,turn", as `head_live::portrait`
/// numbers them) when it is set.
fn test_head(portrait: &str) -> Option<head_live::record::Record> {
    std::env::var_os("KJK_PLAY_OUR_HEAD")?;
    let kit = crate::our_head::kit()?;
    let hair = head_live::paint::settings::var("KJK_HEAD_HAIR_COLOUR")
        .and_then(|name| head_live::hair_colour::named(&name));
    let asked = std::env::var("KJK_PLAY_LOOK").unwrap_or_default();
    let look: Vec<(&str, f64)> = (hair.into_iter())
        .map(|k| (head_live::hair_colour::LOOK_ID, k as f64))
        .chain(asked.split(',').filter_map(|pair| {
            let (id, value) = pair.split_once('=')?;
            Some((id.trim(), value.trim().parse().ok()?))
        }))
        .collect();
    let mut record = head_live::record::Record::of_kit(
        &kit.meta,
        &kit.meta.values(),
        &look,
        portrait.contains("pf"),
        portrait,
        serde_json::Value::Null,
    );
    if let Ok(asked) = std::env::var("KJK_PORTRAIT") {
        let mut numbers = asked.split(',').map(|v| v.trim().parse::<f64>().ok());
        let mut next = || numbers.next().flatten();
        let choice = head_live::portrait::Choice {
            expression: next().map_or(0, |v| v.max(0.0) as usize),
            pose: next().map_or(0, |v| v.max(0.0) as usize),
            turn: next().map_or(0, |v| v.round() as i8),
            background: None,
        };
        choice.write(&mut record);
    }
    Some(record)
}

/// The save sections a session writes for the main character `made`
/// (`start`): their head record, when they have a custom head. A co-op
/// lobby on a new game reads them as it reads a save's.
pub fn sections(made: &CharacterDesc) -> sim::sections::Sections {
    let mut sections = sim::sections::Sections::default();
    if let Some(record) = &made.head {
        sections.set(crate::head_record::section(Seat(0), record));
    }
    sections
}

/// Every seat of `world` given its persona (the defaults; a seat drawn as a
/// body of `bodies`, the seats' in turn, a portrait of that body's sex, so
/// its portrait and voice match), and seat 0 the character `made`, when one
/// was: what was done, a line each.
pub fn start(
    world: &mut SimWorld,
    resolver: &Resolver,
    seats: u8,
    bodies: &[(String, String)],
    made: Option<Made>,
) -> Result<Vec<String>, String> {
    let portraits = Portraits::read(&crate::modules::ResolverSource(resolver))
        .ok_or("portraits.2da: not read")?;
    let appearances = resolver.two_da("appearance");
    let mut notes = Vec::new();
    for seat in (0..seats.max(1)).map(Seat) {
        let female = bodies
            .get(usize::from(seat.0))
            .zip(appearances.as_ref())
            .and_then(|((body, _), table)| portraits.female_body(table, body));
        if let Some(persona) = portraits.default(seat, female) {
            notes.push(format!(
                "seat {}: appearance {}",
                seat.0, persona.appearance
            ));
            world.set_persona(persona);
        }
    }
    let quickly;
    let made = match made {
        Some(Made::Desc(made)) => Some(made),
        Some(Made::Quick {
            class,
            portrait,
            name,
        }) => {
            quickly = quick(world, resolver, (class, portrait, name))?;
            Some(&quickly)
        }
        None => None,
    };
    if let Some(made) = made {
        let creation = creation(&portraits, Seat(0), made)
            .ok_or(format!("portrait {}: not a player's", made.portrait))?;
        notes.push(format!(
            "seat 0 made: {} (class {}, appearance {})",
            made.name, made.class, creation.persona.appearance
        ));
        if let Some(record) = &made.head {
            notes.push(format!(
                "seat 0 head: {} settings, from {}",
                record.settings.len(),
                record.start
            ));
        }
        for section in sections(made).iter() {
            world.set_section(section.clone());
        }
        if classes(world).is_some() {
            world.create(&creation)?;
        } else {
            notes.push("no classes here: the made character's sheet is not applied".into());
            world.set_persona(creation.persona);
        }
    }
    Ok(notes)
}

/// Seat 0's character of a loaded `world` made again as `made`, wearing
/// `gear` (`SimWorld::remake`).
pub fn remake(
    world: &mut SimWorld,
    resolver: &Resolver,
    made: &CharacterDesc,
    gear: &[(&str, u8)],
) -> Result<(), String> {
    let portraits = Portraits::read(&crate::modules::ResolverSource(resolver))
        .ok_or("portraits.2da: not read")?;
    let creation = creation(&portraits, Seat(0), made)
        .ok_or(format!("portrait {}: not a player's", made.portrait))?;
    world.remake(&creation, gear)
}

/// The classes `world`'s level has, if any.
fn classes(world: &SimWorld) -> Option<&sim::levels::Classes> {
    let classes = world.level().scripts()?.classes();
    (!classes.classes.is_empty()).then_some(classes)
}

/// The body `appearance` wearing `armour` is drawn with (`appearance.2da`,
/// as a creature's: the armour's body variation and texture), and the
/// model of `headgear` (an item) on its head, dressed for `aligned`
/// (`creature::align`). A module's own armour or headgear is read from
/// its owner in `owners` (`viewer::Owners`, `viewer::worn_model`).
pub fn wear(
    (resolver, (armour_owner, owner)): (&Resolver, crate::viewer::Owners<'_>),
    tables: &mut asset_odyssey::tables::Tables,
    (appearance, armour, headgear, aligned): crate::headgear::SeatLook,
) -> Option<crate::play::Wear> {
    use asset_odyssey::creature;
    let source = crate::viewer::ResolverSource(resolver);
    let dressed = crate::viewer::OwnItems {
        scene: &source,
        owner: armour_owner.map(crate::viewer::ResolverSource),
    };
    let mut look =
        creature::resolve_appearance(&dressed, u32::from(appearance), armour, tables).ok()?;
    creature::align(&source, &mut look, aligned, tables);
    let dark_step = aligned.step;
    let strides = creature::strides(&source, u32::from(appearance), tables);
    let head_arc_v = creature::head_arc_v(&source, u32::from(appearance), tables);
    Some(crate::play::Wear {
        body: look.body,
        head: look.head?,
        head_texture: look.head_texture,
        texture: look.body_texture,
        headgear: headgear
            .and_then(|item| crate::viewer::worn_model(owner, &source, tables, &item)),
        strides: strides.unwrap_or(crate::play::STRIDES),
        head_arc_v,
        envmap: look.envmap,
        our_head: None,
        dark_step,
    })
}
