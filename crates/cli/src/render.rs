//! Turning simulation state and events into lines of text.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use sim::body::tolerance::{CO2_RAMP, SATURATION_RAMP};
use sim::body::{CauseOfDeath, Status, Vital};
use sim::chemistry::{Element, Substance};
use sim::crew::{Person, PersonId};
use sim::ledger::Account;
use sim::quantity::{Fraction, Moles};
use sim::ship::Subsystem;
use sim::time::Tick;
use sim::{Event, Scenario, TickReport, World};

/// The opening lines of a run.
pub fn header(scenario: &Scenario, world: &World, seed: u64) -> String {
    let mut out = format!("{} · seed {seed}\n", scenario.name);
    for person in &world.crew.members {
        let job = match person.assignment {
            Some(subsystem) => format!(
                "{subsystem}, proficiency {:.0}",
                person.proficiency(subsystem)
            ),
            None => "unassigned".to_owned(),
        };
        let _ = writeln!(out, "  {:<16} {job}", person.name);
    }
    out
}

/// A one-line summary of the ship's state. `report` is the tick that just ran, if any.
pub fn status_line(world: &World, report: Option<&TickReport>) -> String {
    let air = world.air();
    let living: Vec<&Person> = world.crew.living().collect();
    let lowest = |value: fn(&Person) -> Fraction, precision: usize| {
        living
            .iter()
            .map(|person| value(person))
            .reduce(|a, b| if b < a { b } else { a })
            .map_or_else(|| "–".to_owned(), |f| format!("{f:.precision$}"))
    };
    let power_used = report.map_or_else(
        || "–".to_owned(),
        |report| format!("{:.2}", report.power_used.kilowatts()),
    );
    let units: Vec<String> = Subsystem::ALL
        .iter()
        .map(|&subsystem| {
            let bank = world.ship.units(subsystem);
            format!("{subsystem} {}/{}", bank.working(), bank.len())
        })
        .collect();
    format!(
        "{} │ O₂ {:.2} · CO₂ {:.2} │ SpO₂ {} · capacity {} │ alive {}/{} │ power {}/{:.2} kW │ {}",
        world.now,
        air.o2,
        air.co2,
        lowest(|person| person.body.blood.saturation, 1),
        lowest(|person| person.body.capacity, 0),
        living.len(),
        world.crew.members.len(),
        power_used,
        world.ship.reactor.available_power().kilowatts(),
        units.join(" · "),
    )
}

/// The tick's events as log lines.
///
/// Events that happen to several people in the same hour are grouped into one line.
/// Lines follow the order of the processes: failures and air first, then people, then
/// repairs.
pub fn event_lines(world: &World, report: &TickReport) -> Vec<String> {
    let mut machines_and_air = Vec::new();
    let mut statuses: BTreeMap<Status, Vec<PersonId>> = BTreeMap::new();
    let mut deaths: BTreeMap<CauseOfDeath, Vec<PersonId>> = BTreeMap::new();
    let mut ship_lost = false;
    let mut repairs = Vec::new();

    for event in &report.events {
        match event {
            Event::UnitFailed { unit } => machines_and_air.push(format!("{unit} failed")),
            Event::Co2BandChanged { to, co2, .. } => {
                machines_and_air.push(format!("cabin CO₂ is now {to} ({co2:.2})"));
            }
            Event::StatusChanged { person, to, .. } => {
                statuses.entry(*to).or_default().push(*person);
            }
            Event::Died { person, cause } => deaths.entry(*cause).or_default().push(*person),
            Event::ShipLost => ship_lost = true,
            Event::UnitRepaired { unit, by } => {
                repairs.push(format!("{} repaired {unit}", world.crew.get(*by).name));
            }
        }
    }

    let mut lines = machines_and_air;
    for (status, people) in statuses {
        let (who, verb) = names(world, &people);
        let why = reasons(world, people[0]);
        lines.push(format!("{who} {verb} now {status}{why}"));
    }
    for (cause, people) in deaths {
        let (who, _) = names(world, &people);
        lines.push(format!("{who} died of {cause}"));
    }
    if ship_lost {
        lines.push("the ship is lost: no one aboard is alive".to_owned());
    }
    lines.extend(repairs);

    lines
        .into_iter()
        .map(|text| format!("{}   ▸ {text}", report.tick))
        .collect()
}

/// The closing summary: how the voyage ended and where the oxygen went.
pub fn summary(world: &World) -> String {
    let mut out = String::from("\n");
    if world.is_lost() {
        let _ = writeln!(
            out,
            "Ship lost at {}, {} hours after launch.",
            last_death(world).unwrap_or(world.now),
            world.now.0
        );
    } else {
        let _ = writeln!(
            out,
            "Voyage stopped at {} with {} of {} alive.",
            world.now,
            world.crew.living_count(),
            world.crew.members.len()
        );
    }
    let causes = causes_of_death(world);
    if !causes.is_empty() {
        let list: Vec<String> = causes
            .iter()
            .map(|(cause, count)| format!("{count} × {cause}"))
            .collect();
        let _ = writeln!(out, "Deaths: {}.", list.join(", "));
    }

    let ledger = &world.ledger;
    let bodies = |substance| -> Moles {
        world
            .crew
            .members
            .iter()
            .map(|person| ledger.balance(Account::Body(person.id), substance))
            .sum()
    };
    let inhaled = bodies(Substance::O2);
    let exhaled = -bodies(Substance::CO2);
    let rows = [
        (
            "O₂ in the cabin at launch",
            ledger.opening_balance(Account::Cabin, Substance::O2),
        ),
        ("O₂ breathed in by the crew", inhaled),
        ("CO₂ breathed out by the crew", exhaled),
        (
            "O₂ returned by O₂ recovery",
            ledger.balance(Account::OxygenRecovery, Substance::C),
        ),
        (
            "CO₂ vented to space",
            ledger.balance(Account::Space, Substance::CO2),
        ),
        (
            "O₂ in the cabin now",
            ledger.balance(Account::Cabin, Substance::O2),
        ),
        ("O₂ breathed in but not out as CO₂", inhaled - exhaled),
    ];
    let _ = writeln!(out, "\nWhere the oxygen went (from the ledger):");
    for (label, amount) in rows {
        let _ = writeln!(out, "  {label:<36} {:>8} mol", thousands(amount));
    }
    let _ = writeln!(
        out,
        "  The last line is oxygen that left the air for good, bound into body water."
    );

    let (now, opening) = (ledger.atoms(), ledger.opening_atoms());
    let drift: Vec<String> = [Element::C, Element::N, Element::O]
        .iter()
        .map(|&element| {
            format!(
                "{element:?} {:+.0e} mol",
                now.get(element) - opening.get(element)
            )
        })
        .collect();
    let verdict = match ledger.audit() {
        Ok(()) => "passed".to_owned(),
        Err(error) => error.to_string(),
    };
    let _ = write!(
        out,
        "Ledger audit: {verdict}. Atoms gained or lost since launch: {} (floating-point rounding).",
        drift.join(", ")
    );
    out
}

/// "Amara Osei" / "Amara Osei and Chen Wei" / "All 6 crew", with the matching verb.
fn names(world: &World, people: &[PersonId]) -> (String, &'static str) {
    let verb = if people.len() == 1 { "is" } else { "are" };
    let crew_size = world.crew.members.len();
    if people.len() == crew_size && crew_size > 1 {
        return (format!("All {crew_size} crew"), verb);
    }
    let names: Vec<&str> = people
        .iter()
        .map(|&id| world.crew.get(id).name.as_str())
        .collect();
    let who = match names.as_slice() {
        [] => String::new(),
        [only] => (*only).to_owned(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    };
    (who, verb)
}

/// Why a person's capacity is below full, for example `" (SpO₂ below 90%: 89.99%)"`.
fn reasons(world: &World, person: PersonId) -> String {
    let body = &world.crew.get(person).body;
    let co2 = world.air().co2;
    let mut why = Vec::new();
    if body.blood.saturation.value() < SATURATION_RAMP.full {
        // Truncate rather than round, so a value just under 90% never prints as "90.00%".
        let percent = (body.blood.saturation.value() * 10_000.0).floor() / 100.0;
        why.push(format!(
            "SpO₂ below {:.0}%: {percent:.2}%",
            SATURATION_RAMP.full * 100.0
        ));
    }
    if co2.0 > CO2_RAMP.full {
        why.push(format!("cabin CO₂ above {} kPa: {co2:.2}", CO2_RAMP.full));
    }
    if why.is_empty() {
        String::new()
    } else {
        format!(" ({})", why.join("; "))
    }
}

/// A whole number of moles with thousands separators: `32,907`.
fn thousands(amount: Moles) -> String {
    let rounded = format!("{:.0}", amount.0);
    let (sign, digits) = rounded
        .strip_prefix('-')
        .map_or(("", rounded.as_str()), |digits| ("-", digits));
    let mut grouped = String::new();
    for (position, digit) in digits.chars().enumerate() {
        if position > 0 && (digits.len() - position) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    format!("{sign}{grouped}")
}

fn last_death(world: &World) -> Option<Tick> {
    world
        .crew
        .members
        .iter()
        .filter_map(|person| match person.body.vital {
            Vital::Dead { at, .. } => Some(at),
            Vital::Alive => None,
        })
        .max()
}

fn causes_of_death(world: &World) -> BTreeMap<CauseOfDeath, usize> {
    let mut causes = BTreeMap::new();
    for person in &world.crew.members {
        if let Vital::Dead { cause, .. } = person.body.vital {
            *causes.entry(cause).or_insert(0) += 1;
        }
    }
    causes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thousands_groups_digits() {
        assert_eq!(thousands(Moles(32_907.4)), "32,907");
        assert_eq!(thousands(Moles(9.0)), "9");
        assert_eq!(thousands(Moles(1_234_567.0)), "1,234,567");
        assert_eq!(thousands(Moles(-4_000.0)), "-4,000");
    }
}
