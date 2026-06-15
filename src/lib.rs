//! SSD1306 OLED driver for STM32F103 via bit-banged I2C.
//!
//! Wraps [`embassy_bitbang_i2c`] and [`ssd1306`] into a single struct,
//! auto-configuring the display for 128x64 in buffered graphics mode.
//! Uses bit-banged I2C via GPIO pins to work around the STM32F1 hardware
//! I2C peripheral bug.
//!
//! # Cargo.toml
//! ```toml
//! [dependencies]
//! embassy-ssd1306 = { path = "../embassy-ssd1306" }
//! embassy-stm32 = { version = "0.6", features = ["stm32f103c8"] }
//! embedded-graphics = "0.8"
//! ```
//!
//! # Quick start
//!
//! ```ignore
//! use embassy_ssd1306::Ssd1306Display;
//! use embassy_stm32::gpio::{Flex, Speed};
//!
//! // 1. Create pins - configured as open-drain with pull-up
//! let mut scl = Flex::new(p.PB6);
//! scl.set_as_input_output(Speed::VeryHigh);
//! scl.set_high();
//! let mut sda = Flex::new(p.PB7);
//! sda.set_as_input_output(Speed::VeryHigh);
//! sda.set_high();
//!
//! // 2. Create and init display
//! let mut display = Ssd1306Display::new(scl, sda, 100_000);
//! display.init().unwrap();
//!
//! // 3. Draw text with embedded-graphics
//! use embedded_graphics::{prelude::*, mono_font::{ascii::FONT_6X9, MonoTextStyle}, pixelcolor::BinaryColor, text::Text};
//! let style = MonoTextStyle::new(&FONT_6X9, BinaryColor::On);
//! display.clear(BinaryColor::Off).unwrap();
//! Text::new("Hello!", Point::new(0, 10), style).draw(&mut display).unwrap();
//! display.flush().unwrap();
//! ```

#![no_std]

// Re-export the I2cPin trait so users can find it without depending on embassy-bitbang-i2c directly.
pub use embassy_bitbang_i2c::I2cPin;

use display_interface::DisplayError;
use display_interface_i2c::I2CInterface;
use embassy_bitbang_i2c::BitBangI2c;
use embedded_graphics::{
    draw_target::DrawTarget,
    geometry::{OriginDimensions, Size},
    pixelcolor::BinaryColor,
    Pixel,
};
use ssd1306::{
    mode::BufferedGraphicsMode,
    prelude::*,
    I2CDisplayInterface, Ssd1306,
};

/// SSD1306 128x64 display driven via bit-banged I2C.
///
/// Generic over the SCL and SDA pin types, which must implement [`I2cPin`].
/// Pins must be pre-configured as open-drain with pull-up before passing
/// to [`new`](Ssd1306Display::new).
pub struct Ssd1306Display<Scl, Sda>
where
    Scl: I2cPin,
    Sda: I2cPin,
{
    inner: Ssd1306<
        I2CInterface<BitBangI2c<Scl, Sda>>,
        DisplaySize128x64,
        BufferedGraphicsMode<DisplaySize128x64>,
    >,
}

impl<Scl: I2cPin, Sda: I2cPin> Ssd1306Display<Scl, Sda> {
    /// Create a new display driver.
    ///
    /// `freq` is the target I2C clock frequency in Hz (e.g. `100_000`).
    /// Pins must already be configured as open-drain with pull-up
    /// (e.g. `scl.set_as_input_output(Speed::VeryHigh); scl.set_high();`).
    pub fn new(scl: Scl, sda: Sda, freq: u32) -> Self {
        let i2c = BitBangI2c::new(scl, sda, freq);
        let interface = I2CDisplayInterface::new(i2c);
        let inner = Ssd1306::new(interface, DisplaySize128x64, DisplayRotation::Rotate0)
            .into_buffered_graphics_mode();
        Self { inner }
    }

    /// Initialize the display (sends init command sequence).
    pub fn init(&mut self) -> Result<(), DisplayError> {
        self.inner.init()
    }

    /// Flush the internal buffer to the display hardware.
    pub fn flush(&mut self) -> Result<(), DisplayError> {
        self.inner.flush()
    }

    /// Clear the internal buffer (does NOT flush).
    pub fn clear_buffer(&mut self) {
        self.inner.clear_buffer()
    }

    /// Turn the display on or off.
    pub fn set_display_on(&mut self, on: bool) -> Result<(), DisplayError> {
        self.inner.set_display_on(on)
    }

    /// Consume the driver and return the inner I2C bus.
    pub fn release(self) -> I2CInterface<BitBangI2c<Scl, Sda>> {
        self.inner.release()
    }
}

// --- embedded-graphics integration ---

impl<Scl: I2cPin, Sda: I2cPin> DrawTarget for Ssd1306Display<Scl, Sda> {
    type Color = BinaryColor;
    type Error = DisplayError;

    fn draw_iter<I>(&mut self, pixels: I) -> Result<(), Self::Error>
    where
        I: IntoIterator<Item = Pixel<Self::Color>>,
    {
        self.inner.draw_iter(pixels)
    }

    fn clear(&mut self, color: BinaryColor) -> Result<(), Self::Error> {
        DrawTarget::clear(&mut self.inner, color)
    }
}

impl<Scl: I2cPin, Sda: I2cPin> OriginDimensions for Ssd1306Display<Scl, Sda> {
    fn size(&self) -> Size {
        Size::new(128, 64)
    }
}
