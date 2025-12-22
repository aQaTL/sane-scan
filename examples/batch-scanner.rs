use std::{env, ffi::CString, str::FromStr};

use sane_scan::{DeviceOption, DeviceOptionValue, Sane};

fn main() {
    let sane = Sane::init_1_0().expect("Cannot init sane");

    // Open Scanner
    let mut dev = match env::var("SCANNER") {
        Ok(name) => sane.open_device_by_name(name.as_str()),
        Err(_) => sane
            .get_devices()
            .expect("Cannot scan for scanners")
            .iter()
            .nth(0)
            .expect("No Scanner found")
            .open(),
    }
    .expect("Cannot open scanner");

    // Get available options
    let available_opts = dev.get_options().expect("Cannot read options");

    // Set options form env
    if let Ok(settings) = env::var("SCANNER_OPTS") {
        for setting in settings.split(",") {
            let mut setting = setting.split("=");
            let Some(key) = setting.next() else {
                continue;
            };
            let Some(value) = setting.next() else {
                continue;
            };

            let Ok(key) = CString::from_str(key) else {
                continue;
            };
            let Some(opt) = available_opts.iter().find(|x| x.name == key) else {
                println!("Cannot find option {:?}", key);
                continue;
            };

            let value = DeviceOptionValue::from_str(opt, value);
            let Ok(_) = dev.set_option(opt, value) else {
                println!("Cannot set option {:?}", key);
                continue;
            };
        }
    }

    // Print current options
    for opt in available_opts {
        let Ok(value) = dev.get_option(&opt) else {
            continue;
        };
        println!("{:?} = {:?}", opt.name, value);
    }

    // Start scanning
    let mut scan = dev.start_scan();

    loop {
        let mut img = match scan.next_image() {
            Ok(img) => img,
            Err(e) => {
                println!("Stopped scanning: {:?}", e);
                break;
            }
        };

        let data = img.read_to_vec().unwrap();

        println!(
            "Read {} bytes for image with {:?}",
            data.len(),
            img.parameters
        );
    }
}
