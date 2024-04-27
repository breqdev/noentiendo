use crate::memory::{
  mos652x::{InterruptRegister, Port, PortRegisters, ShiftRegister, Timer, TimerOutput},
  ActiveInterrupt, Memory,
};

use super::ActiveTransition;

#[allow(dead_code)]
pub mod sr_control_bits {
  pub const SHIFT_DISABLED: u8 = 0b000;
  pub const SHIFT_IN_BY_T2: u8 = 0b001;
  pub const SHIFT_IN_BY_SYSTEM_CLOCK: u8 = 0b010;
  pub const SHIFT_IN_BY_EXTERNAL_CLOCK: u8 = 0b011; // PB6?

  pub const SHIFT_OUT_FREE_RUN: u8 = 0b100; // runs by T2, but disables the counter to run forever
  pub const SHIFT_OUT_BY_T2: u8 = 0b101;
  pub const SHIFT_OUT_BY_SYSTEM_CLOCK: u8 = 0b110;
  pub const SHIFT_OUT_BY_EXTERNAL_CLOCK: u8 = 0b111; // PB6?
}

#[allow(dead_code)]
pub mod pcr_control_bits {
  pub const CB2_DIRECTION: u8 = 0b10000000; // 1 = output, 0 = input
  pub const CB2_OUTPUT_MODE: u8 = 0b01000000; // 0 = pulse, 1 = manual
  pub const CB2_OUTPUT_TYPE: u8 = 0b00100000; // just read the datasheet for this one
  pub const CB2_INPUT_ACTIVE_TRANSITION: u8 = 0b01000000; // 0 = falling, 1 = rising
  pub const CB2_INPUT_CLEAR_ON_OUTPUT: u8 = 0b00100000; // 0 = clear the interrupt flag when reading port B output, 1 = don't
  pub const CB1_ACTIVE_TRANSITION: u8 = 0b00010000; // 0 = falling, 1 = rising

  pub const CA2_DIRECTION: u8 = 0b00001000; // 1 = output, 0 = input
  pub const CA2_OUTPUT_MODE: u8 = 0b00000100; // 0 = pulse, 1 = manual
  pub const CA2_OUTPUT_TYPE: u8 = 0b00000010; // just read the datasheet for this one
  pub const CA2_INPUT_ACTIVE_TRANSITION: u8 = 0b00000100; // 0 = falling, 1 = rising
  pub const CA2_INPUT_CLEAR_ON_OUTPUT: u8 = 0b00000010; // 0 = clear the interrupt flag when reading port A output, 1 = don't
  pub const CA1_ACTIVE_TRANSITION: u8 = 0b00000001; // 0 = falling, 1 = rising
}

/// The MOS 6522 Versatile Interface Adapter (VIA). Contains two ports,
/// two timers, a shift register, and some interrupt and control registers.
/// Source: <http://archive.6502.org/datasheets/mos_6522_preliminary_nov_1977.pdf>
pub struct Via {
  a: PortRegisters,
  b: PortRegisters,
  t1: Timer,
  t2: Timer,
  sr: ShiftRegister,
  interrupts: InterruptRegister,
  pcr: u8, // peripheral control register
  interrupt_connected: bool,
}

#[allow(dead_code)]
pub mod interrupt_bits {
  pub const MASTER: u8 = 0b10000000;
  pub const T1: u8 = 0b01000000;
  pub const T2: u8 = 0b00100000;
  pub const CB1: u8 = 0b00010000;
  pub const CB2: u8 = 0b00001000;
  pub const SR: u8 = 0b00000100;
  pub const CA1: u8 = 0b00000010;
  pub const CA2: u8 = 0b00000001;
}

impl Via {
  pub fn new(a: Box<dyn Port>, b: Box<dyn Port>, interrupt_connected: bool) -> Self {
    Self {
      a: PortRegisters::new(a),
      b: PortRegisters::new(b),
      t1: Timer::new(),
      t2: Timer::new(),
      sr: ShiftRegister::new(),
      interrupts: InterruptRegister::new(),
      pcr: 0,
      interrupt_connected,
    }
  }
}

impl Memory for Via {
  fn read(&mut self, address: u16) -> u8 {
    match address % 0x10 {
      0x00 => self.b.read(),
      0x01 => self.a.read(), // TODO: controls handshake?
      0x02 => self.b.ddr,
      0x03 => self.a.ddr,
      0x04 => {
        self.interrupts.clear_flag(interrupt_bits::T1);
        (self.t1.counter & 0xff) as u8
      }
      0x05 => ((self.t1.counter >> 8) & 0xff) as u8,
      0x06 => (self.t1.latch & 0xff) as u8,
      0x07 => ((self.t1.latch >> 8) & 0xff) as u8,
      0x08 => {
        self.interrupts.clear_flag(interrupt_bits::T2);
        (self.t2.counter & 0xff) as u8
      }
      0x09 => ((self.t2.counter >> 8) & 0xff) as u8,
      0x0a => self.sr.data,
      0x0b => {
        let t1_output_enable = match self.t1.output {
          TimerOutput::None => false,
          TimerOutput::Pulse => true,
          _ => unreachable!(),
        };

        let t2_pulse_counting = match self.t2.output {
          TimerOutput::None => false,
          TimerOutput::PulseCount => true,
          _ => unreachable!(),
        };

        (t1_output_enable as u8) << 7
          | (self.t1.continuous as u8) << 6
          | (t2_pulse_counting as u8) << 5
          | self.sr.control << 2
          | (self.b.latch_enabled as u8) << 1
          | (self.a.latch_enabled as u8)
      }
      0x0c => self.pcr,
      0x0d => self.interrupts.read_flags(),
      0x0e => self.interrupts.read_enable(),
      0x0f => self.a.read(),
      _ => unreachable!(),
    }
  }

  fn write(&mut self, address: u16, value: u8) {
    match address % 0x10 {
      0x00 => self.b.write(value),
      0x01 => self.a.write(value), // TODO: controls handshake?
      0x02 => self.b.ddr = value,
      0x03 => self.a.ddr = value,
      0x04 => self.t1.latch = (self.t1.latch & 0xff00) | (value as u16),
      0x05 => {
        self.t1.latch = (self.t1.latch & 0x00ff) | ((value as u16) << 8);
        self.t1.counter = self.t1.latch as i32;
        self.t1.running = true;
        self.interrupts.clear_flag(interrupt_bits::T1);
      }
      0x06 => self.t1.latch = (self.t1.latch & 0xff00) | (value as u16),
      0x07 => {
        self.t1.latch = (self.t1.latch & 0x00ff) | ((value as u16) << 8);
        self.interrupts.clear_flag(interrupt_bits::T1);
      }
      0x08 => self.t2.latch = (self.t2.latch & 0xff00) | (value as u16),
      0x09 => {
        self.t2.latch = (self.t2.latch & 0x00ff) | ((value as u16) << 8);
        self.t2.counter = self.t2.latch as i32;
        self.t2.running = true;
        self.interrupts.clear_flag(interrupt_bits::T2);
      }
      0x0a => self.sr.data = value,
      0x0b => {
        self.t1.continuous = (value & 0b01000000) != 0;
        self.sr.control = (value & 0b00011100) >> 2;
        self.b.latch_enabled = (value & 0b00000010) != 0;
        self.a.latch_enabled = (value & 0b00000001) != 0;

        self.t1.output = if (value & 0b10000000) != 0 {
          TimerOutput::Pulse
        } else {
          TimerOutput::None
        };
        self.t2.output = if (value & 0b00100000) != 0 {
          TimerOutput::PulseCount
        } else {
          TimerOutput::None
        };
      }
      0x0c => self.pcr = value,
      0x0d => {
        self.interrupts.clear_flag(!value);
      }
      0x0e => self.interrupts.write_enable(value),
      0x0f => self.a.write(value),
      _ => unreachable!(),
    }
  }

  fn reset(&mut self) {
    self.a.reset();
    self.b.reset();
  }

  fn poll(&mut self, cycles_since_poll: u64, total_cycle_count: u64) -> ActiveInterrupt {
    let mut active_interrupt = ActiveInterrupt::None;

    if self.t1.poll(cycles_since_poll, total_cycle_count) {
      self.interrupts.set_flag(interrupt_bits::T1);

      if self.interrupts.is_enabled(interrupt_bits::T1) {
        active_interrupt = ActiveInterrupt::IRQ;
      }
    }

    if self.t2.poll(cycles_since_poll, total_cycle_count) {
      self.interrupts.set_flag(interrupt_bits::T2);

      if self.interrupts.is_enabled(interrupt_bits::T2) {
        active_interrupt = ActiveInterrupt::IRQ;
      }
    }

    let (ca1, ca2) = self.a.poll(cycles_since_poll, total_cycle_count);
    let (cb1, cb2) = self.b.poll(cycles_since_poll, total_cycle_count);

    if (self.pcr & pcr_control_bits::CA1_ACTIVE_TRANSITION == 0 && ca1 == ActiveTransition::Rising)
      || (self.pcr & pcr_control_bits::CA1_ACTIVE_TRANSITION != 0
        && ca1 == ActiveTransition::Falling)
    {
      self.interrupts.set_flag(interrupt_bits::CA1);

      if self.interrupts.is_enabled(interrupt_bits::CA1) {
        active_interrupt = ActiveInterrupt::IRQ;
      }
    }

    if (self.pcr & pcr_control_bits::CA2_DIRECTION != 0)
      && (self.pcr & pcr_control_bits::CA2_INPUT_ACTIVE_TRANSITION == 0
        && ca2 == ActiveTransition::Rising)
      || (self.pcr & pcr_control_bits::CA2_INPUT_ACTIVE_TRANSITION != 0
        && ca2 == ActiveTransition::Falling)
    {
      self.interrupts.set_flag(interrupt_bits::CA2);

      if self.interrupts.is_enabled(interrupt_bits::CA2) {
        active_interrupt = ActiveInterrupt::IRQ;
      }
    }

    if (self.pcr & pcr_control_bits::CB1_ACTIVE_TRANSITION == 0 && cb1 == ActiveTransition::Rising)
      || (self.pcr & pcr_control_bits::CB1_ACTIVE_TRANSITION != 0
        && cb1 == ActiveTransition::Falling)
    {
      self.interrupts.set_flag(interrupt_bits::CB1);

      if self.interrupts.is_enabled(interrupt_bits::CB1) {
        active_interrupt = ActiveInterrupt::IRQ;
      }
    }

    if (self.pcr & pcr_control_bits::CB2_DIRECTION != 0)
      && (self.pcr & pcr_control_bits::CB2_INPUT_ACTIVE_TRANSITION == 0
        && cb2 == ActiveTransition::Rising)
      || (self.pcr & pcr_control_bits::CB2_INPUT_ACTIVE_TRANSITION != 0
        && cb2 == ActiveTransition::Falling)
    {
      self.interrupts.set_flag(interrupt_bits::CB2);

      if self.interrupts.is_enabled(interrupt_bits::CB2) {
        active_interrupt = ActiveInterrupt::IRQ;
      }
    }

    if self.interrupt_connected {
      active_interrupt
    } else {
      ActiveInterrupt::None
    }
  }
}

#[cfg(test)]
mod tests {
  use crate::memory::mos652x::NullPort;

  use super::*;

  #[test]
  fn test_read_write() {
    let mut via = Via::new(Box::new(NullPort::new()), Box::new(NullPort::new()), true);

    // writes without DDR shouldn't be reflected in reads
    via.write(0x00, 0b10101010);
    assert_eq!(0, via.read(0x00));
    via.write(0x01, 0b00110011);
    assert_eq!(0, via.read(0x01));

    // write to the DDR
    via.write(0x02, 0b11110000);
    via.write(0x03, 0b00111100);

    // now, our past writes should be reflected in reads
    // (masked by the DDR)
    assert_eq!(0b10100000, via.read(0x00));
    assert_eq!(0b11110000, via.read(0x02));
    assert_eq!(0b00110000, via.read(0x01));
    assert_eq!(0b00111100, via.read(0x03));

    // and future writes should be reflected in reads
    via.write(0x00, 0b01010101);
    assert_eq!(0b01010000, via.read(0x00));
  }

  #[test]
  fn test_timer_1() {
    let mut via = Via::new(Box::new(NullPort::new()), Box::new(NullPort::new()), true);

    // enable timer 1 interrupts
    via.write(0x0e, interrupt_bits::MASTER | interrupt_bits::T1);

    // set the timer to count down from 0x10
    via.write(0x04, 0x10);
    via.write(0x05, 0x00);

    for _ in 0..0x0F {
      assert_eq!(ActiveInterrupt::None, via.poll(1, 0));
    }

    assert_eq!(ActiveInterrupt::IRQ, via.poll(1, 0));

    // polling again shouldn't do anything
    for _ in 0..0x20 {
      assert_eq!(ActiveInterrupt::None, via.poll(1, 0));
    }
  }

  #[test]
  fn test_timer_2() {
    let mut via = Via::new(Box::new(NullPort::new()), Box::new(NullPort::new()), true);

    // enable timer 2 interrupts
    via.write(0x0e, interrupt_bits::MASTER | interrupt_bits::T2);

    // set the timer to count down from 0x1234
    via.write(0x08, 0x34);

    // polling now shouldn't do anything
    assert_eq!(ActiveInterrupt::None, via.poll(1, 0));

    // timer begins when the high byte is written
    via.write(0x09, 0x12);

    for _ in 0..0x1233 {
      assert_eq!(ActiveInterrupt::None, via.poll(1, 0));
    }

    assert_eq!(ActiveInterrupt::IRQ, via.poll(1, 0));
  }

  #[test]
  fn test_t1_continuous() {
    let mut via = Via::new(Box::new(NullPort::new()), Box::new(NullPort::new()), true);

    // enable timer 1 interrupts
    via.write(0x0e, interrupt_bits::MASTER | interrupt_bits::T1);

    // set timer 1 to continuous mode
    via.write(0x0b, 0b01000000);

    // set the timer to count down from 0x10
    via.write(0x04, 0x10);
    via.write(0x05, 0x00);

    for _ in 0..0x0F {
      assert_eq!(ActiveInterrupt::None, via.poll(1, 0));
    }

    assert_eq!(ActiveInterrupt::IRQ, via.poll(1, 0));

    for _ in 0..0x0F {
      assert_eq!(ActiveInterrupt::None, via.poll(1, 0));
    }

    assert_eq!(ActiveInterrupt::IRQ, via.poll(1, 0));
  }

  #[test]
  fn test_ier_register() {
    let mut via = Via::new(Box::new(NullPort::new()), Box::new(NullPort::new()), true);

    // put something in the register
    via.write(
      0x0e,
      interrupt_bits::MASTER | interrupt_bits::T1 | interrupt_bits::SR,
    );

    // we should read this with the master bit cleared
    assert_eq!(interrupt_bits::T1 | interrupt_bits::SR, via.read(0x0e));

    // *set* bits -- this shouldn't clear any
    via.write(
      0x0e,
      interrupt_bits::MASTER | interrupt_bits::T1 | interrupt_bits::T2,
    );
    assert_eq!(
      interrupt_bits::T1 | interrupt_bits::SR | interrupt_bits::T2,
      via.read(0x0e)
    );

    // *clear* bits
    via.write(0x0e, interrupt_bits::T2 | interrupt_bits::SR);
    assert_eq!(interrupt_bits::T1, via.read(0x0e));
  }

  #[test]
  fn test_ier_timers() {
    let mut via = Via::new(Box::new(NullPort::new()), Box::new(NullPort::new()), true);

    // enable timer 1 interrupts
    via.write(0x0e, interrupt_bits::MASTER | interrupt_bits::T1);

    // set timer 1 to count down from 0x10
    via.write(0x04, 0x10);
    via.write(0x05, 0x00);

    // set timer 2 to count down from 0x08
    via.write(0x08, 0x08);
    via.write(0x09, 0x00);

    // timer 1 should interrupt first
    for _ in 0..0x0F {
      assert_eq!(ActiveInterrupt::None, via.poll(1, 0));
    }

    assert_eq!(ActiveInterrupt::IRQ, via.poll(1, 0));
  }

  #[test]
  fn test_interrupt_disconnected() {
    let mut via = Via::new(Box::new(NullPort::new()), Box::new(NullPort::new()), false);

    // enable timer 1 interrupts
    via.write(0x0e, interrupt_bits::MASTER | interrupt_bits::T1);

    // set timer 1 to count down from 0x10
    via.write(0x04, 0x10);
    via.write(0x05, 0x00);
    // timer 1 should interrupt first
    for _ in 0..0x0F {
      assert_eq!(ActiveInterrupt::None, via.poll(1, 0));
    }

    assert_eq!(ActiveInterrupt::None, via.poll(1, 0));
  }

  #[test]
  fn test_ifr() {
    let mut via = Via::new(Box::new(NullPort::new()), Box::new(NullPort::new()), true);

    // enable timer 1 interrupts
    via.write(0x0e, interrupt_bits::MASTER | interrupt_bits::T1);

    // set timer 1 to continuous mode
    via.write(0x0b, 0b01000000);

    // set timer 1 to count down from 0x10
    via.write(0x04, 0x10);
    via.write(0x05, 0x00);

    // set timer 2 to count down from 0x08
    via.write(0x08, 0x08);
    via.write(0x09, 0x00);

    // timer 2 shouldn't trigger an interrupt
    for _ in 0..0x08 {
      assert_eq!(ActiveInterrupt::None, via.poll(1, 0));
    }

    // ...but the flag register should be set
    assert_eq!(interrupt_bits::T2, via.read(0x0d));

    // timer 1 should then trigger an interrupt
    for _ in 0..0x07 {
      assert_eq!(ActiveInterrupt::None, via.poll(1, 0));
    }
    assert_eq!(ActiveInterrupt::IRQ, via.poll(1, 0));

    // ...and set the corresponding flag, plus the master bit
    assert_eq!(
      interrupt_bits::MASTER | interrupt_bits::T1 | interrupt_bits::T2,
      via.read(0x0d)
    );

    // clearing the master bit should have no effect
    via.write(0x0d, !interrupt_bits::MASTER);
    assert_eq!(
      interrupt_bits::MASTER | interrupt_bits::T1 | interrupt_bits::T2,
      via.read(0x0d)
    );

    // clearing just timer 1 should clear the master bit
    via.write(0x0d, !interrupt_bits::T1);
    assert_eq!(interrupt_bits::T2, via.read(0x0d));

    // clearing timer 2 should work as expected
    via.write(0x0d, !interrupt_bits::T2);
    assert_eq!(0, via.read(0x0d));

    // if we let timer 1 run again, it should set the flag again
    for _ in 0..0x0F {
      assert_eq!(ActiveInterrupt::None, via.poll(1, 0));
    }
    assert_eq!(ActiveInterrupt::IRQ, via.poll(1, 0));
  }
}
