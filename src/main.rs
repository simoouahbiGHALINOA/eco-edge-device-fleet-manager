use eco_edge_device_fleet_manager::{Device, plan};

fn main() {
    let devices = [
        Device {
            id: "device-b".into(),
            version: "1".into(),
            online: true,
        },
        Device {
            id: "device-a".into(),
            version: "1".into(),
            online: true,
        },
    ];
    match plan(&devices, "2", 1) {
        Ok(result) => println!("rollout batch: {:?}", result.selected),
        Err(error) => {
            eprintln!("rollout planning failed: {error:?}");
            std::process::exit(1);
        }
    }
}
