use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Device {
    pub id: String,
    pub version: String,
    pub online: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct RolloutPlan {
    pub selected: Vec<String>,
    pub already_current: usize,
    pub offline: usize,
    pub deferred: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub enum PlanError {
    InvalidTargetOrBatch,
    DuplicateDeviceId,
    EmptyDeviceField,
}

pub fn plan(devices: &[Device], target: &str, batch_size: usize) -> Result<RolloutPlan, PlanError> {
    if target.trim().is_empty() || batch_size == 0 {
        return Err(PlanError::InvalidTargetOrBatch);
    }
    let mut ids = BTreeSet::new();
    let mut eligible = Vec::new();
    let mut already_current = 0;
    let mut offline = 0;
    for device in devices {
        if device.id.trim().is_empty() || device.version.trim().is_empty() {
            return Err(PlanError::EmptyDeviceField);
        }
        if !ids.insert(device.id.as_str()) {
            return Err(PlanError::DuplicateDeviceId);
        }
        if device.version == target {
            already_current += 1;
        } else if device.online {
            eligible.push(device.id.as_str());
        } else {
            offline += 1;
        }
    }
    eligible.sort_unstable();
    let deferred = eligible.len().saturating_sub(batch_size);
    let selected = eligible
        .into_iter()
        .take(batch_size)
        .map(str::to_owned)
        .collect();
    Ok(RolloutPlan {
        selected,
        already_current,
        offline,
        deferred,
    })
}

#[cfg(test)]
mod tests {
    use super::{Device, PlanError, RolloutPlan, plan};

    #[test]
    fn creates_a_sorted_bounded_batch_and_counts_skips() {
        let devices = [
            Device {
                id: "zeta".into(),
                version: "1".into(),
                online: true,
            },
            Device {
                id: "alpha".into(),
                version: "1".into(),
                online: true,
            },
            Device {
                id: "offline".into(),
                version: "1".into(),
                online: false,
            },
            Device {
                id: "current".into(),
                version: "2".into(),
                online: true,
            },
        ];
        assert_eq!(
            plan(&devices, "2", 1).expect("valid fleet"),
            RolloutPlan {
                selected: vec!["alpha".into()],
                already_current: 1,
                offline: 1,
                deferred: 1,
            }
        );
    }

    #[test]
    fn rejects_duplicate_devices_and_zero_batch() {
        let device = Device {
            id: "same".into(),
            version: "1".into(),
            online: true,
        };
        assert_eq!(
            plan(&[device.clone(), device], "2", 1),
            Err(PlanError::DuplicateDeviceId)
        );
        assert_eq!(plan(&[], "2", 0), Err(PlanError::InvalidTargetOrBatch));
    }
}
