mod mos6502;

fn main() {
    let mut cpu = mos6502::Mos6502::new();
    let mut ram = mos6502::Ram::new();
    cpu.reset();
    println!("Viam64 - A Commodore 64 emulator!");
}
