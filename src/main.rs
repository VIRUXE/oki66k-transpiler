use std::fs::File;
use std::io::{self, BufRead};

mod parser;
mod lifter;
mod compiler;

use crate::parser::{parse_line, parse_c_line};
use crate::lifter::lift_to_c;
use crate::compiler::compile_to_asm;

#[derive(Debug, Clone, PartialEq)]
pub enum Register {
    A,      // Accumulator
    X1, X2, // Index registers
    DP,     // Data pointer
    USP, SSP, // Stack pointers
    LRB,    // Lower register bank
    PSW,    // Program status word
    R(u8),  // r0-r7
    ER(u8), // er0-er3 (16-bit register pairs)
    SFR(String), // Special Function Registers
}

#[derive(Debug, Clone, PartialEq)]
pub enum Operand {
    Immediate(i32),
    Register(Register),
    Address(u16),
    OffsetAddress(u16), // off(N16)
    Indexed(Register, i32), // N[X1]
    Bit(Register, u8), // r0.7
    Label(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Instruction {
    pub label: Option<String>,
    pub mnemonic: String,
    pub operands: Vec<Operand>,
    pub address: u16,
    pub hex: String,
    pub comment: Option<String>,
}

fn main() -> io::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        println!("Usage: oki66k-transpiler [--compile] <input.asm | input.c>");
        return Ok(());
    }

    let mut compile_mode = false;
    let mut input_idx = 1;

    if args[1] == "--compile" {
        compile_mode = true;
        input_idx = 2;
    }

    if input_idx >= args.len() {
        println!("Usage: oki66k-transpiler [--compile] <input.asm | input.c>");
        return Ok(());
    }

    let input_path = &args[input_idx];
    let is_c_input = input_path.ends_with(".c");
    let file = File::open(input_path)?;
    let reader = io::BufReader::new(file);

    if !compile_mode && !is_c_input {
        println!("// OKI 66k Lifted C Code - Auto-generated\n");
        println!("#include \"msm66k.h\"\n");
        println!("void firmware_reconstruction(void) {{");
    }

    let mut _line_num = 1;
    for line in reader.lines() {
        let line = line?;
        
        let instr_opt = if is_c_input {
            parse_c_line(&line)
        } else {
            parse_line(&line)
        };

        if let Some(instr) = instr_opt {
            if is_c_input || compile_mode {
                println!("{}", compile_to_asm(&instr));
            } else {
                println!("{}", lift_to_c(&instr));
            }
        } else {
            if !line.trim().is_empty() && !line.contains(";") && !is_c_input {
                 println!("    /* ASM_DIRECTIVE: {} */", line.trim());
            } else if is_c_input && (line.contains("#include") || line.contains("// OKI 66k") || line.contains("firmware_reconstruction") || line.trim() == "}") {
                 // skip C metadata and function wrapper
            } else if is_c_input && line.contains("// UNPARSED: ") {
                 println!("{}", line.replace("// UNPARSED: ", ""));
            } else if is_c_input && line.contains("/* ASM_DIRECTIVE: ") {
                 let directive = line.replace("/* ASM_DIRECTIVE: ", "").replace(" */", "");
                 println!("{}", directive);
            } else if !is_c_input {
                 if line.trim().starts_with(";") {
                     println!("    // {}", line.trim().trim_start_matches(';').trim());
                 } else {
                     println!("{}", line);
                 }
            } else {
                 println!("{}", line);
            }
        }
        _line_num += 1;
    }

    if !compile_mode && !is_c_input {
        println!("}}");
    }

    Ok(())
}
