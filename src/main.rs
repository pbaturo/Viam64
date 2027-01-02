use viam64::mos6502;

fn main() {
    let mut cpu = mos6502::Mos6502::new();
    cpu.reset();
    println!("Viam64 - A Commodore 64 emulator!");
}
