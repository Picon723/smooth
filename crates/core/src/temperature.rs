//! Windows names thermal zones according to the firmware. A generic zone is not a CPU sensor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reading {
    pub cpu: bool,
    pub celsius: u8,
}

/// Prefer an explicitly named CPU zone, then the warmest valid reading of the same kind.
pub fn select(zones: impl Iterator<Item = (String, i32)>) -> Option<Reading> {
    zones
        .filter_map(|(name, tenths)| {
            if !(2732..=4231).contains(&tenths) {
                return None;
            }
            let degrees = (tenths as f64 / 10.0 - 273.15).round();
            let leaf = name.rsplit(['.', '\\']).next()?.split('#').next()?.to_ascii_uppercase();
            let cpu = leaf.strip_prefix("CPU").is_some_and(|rest| rest.chars().all(|c| c.is_ascii_digit() || c == '_'));
            Some(Reading { cpu, celsius: degrees as u8 })
        })
        .max_by_key(|r| (r.cpu, r.celsius))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn read(values: &[(&str, i32)]) -> Option<Reading> {
        select(values.iter().map(|&(name, t)| (name.into(), t)))
    }

    #[test]
    fn generic_zone_is_system_temperature() {
        assert_eq!(read(&[(r"\_TZ.THRM", 3452), ("TZ01", 3502)]), Some(Reading { cpu: false, celsius: 77 }));
        assert_eq!(read(&[("CPU", 0), ("THRM", 65535)]), None);
    }

    #[test]
    fn explicit_cpu_wins() {
        assert_eq!(read(&[("GPU", 3662), (r"\_TZ.CPU0", 3332), ("CPU1", 3400)]), Some(Reading { cpu: true, celsius: 67 }));
    }
}
