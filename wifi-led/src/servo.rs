use core::sync::atomic::{AtomicU32, Ordering};
use embassy_time::{Duration, Timer};
use esp_hal::gpio::DriveMode;
use esp_hal::ledc::channel::ChannelIFace;
use esp_hal::ledc::timer::TimerIFace;
use esp_hal::ledc::{HighSpeed, Ledc, channel, timer};
use esp_hal::time::Rate;
use embedded_hal::pwm::SetDutyCycle;

pub static SERVO_ANGLE: AtomicU32 = AtomicU32::new(90);

#[embassy_executor::task]
pub async fn servo_task(
    mut ledc: Ledc<'static>,
    gpio: esp_hal::gpio::Gpio33,
) {
    let mut hstimer0 = ledc.timer::<HighSpeed>(timer::Number::Timer0);
    hstimer0
        .configure(timer::config::Config {
            duty: timer::config::Duty::Duty12Bit,
            clock_source: timer::HSClockSource::APBClk,
            frequency: Rate::from_hz(50),
        })
        .unwrap();

    let mut channel0 = ledc.channel(channel::Number::Channel0, gpio);
    channel0
        .configure(channel::config::Config {
            timer: &hstimer0,
            duty_pct: 10,
            drive_mode: DriveMode::PushPull,
        })
        .unwrap();

    let max_duty_cycle = channel0.max_duty_cycle() as u32;
    let min_duty = (25 * max_duty_cycle) / 1000;
    let max_duty = (125 * max_duty_cycle) / 1000;
    let duty_gap = max_duty - min_duty;

    let mut current_angle = 90u32;

    loop {
        let target_angle = SERVO_ANGLE.load(Ordering::Relaxed);

        if target_angle != current_angle {
            let duty = min_duty + ((target_angle * duty_gap) / 180);
            channel0.set_duty_cycle(duty as u16).unwrap();
            current_angle = target_angle;
        }

        Timer::after(Duration::from_millis(50)).await;
    }
}

fn duty_from_angle(deg: u32, min_duty: u32, duty_gap: u32) -> u16 {
    let duty = min_duty + ((deg * duty_gap) / 180);
    duty as u16
}