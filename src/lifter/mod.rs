use crate::{Instruction, Operand, Register};

pub fn lift_to_c(instr: &Instruction) -> String {
    let mut output = String::new();

    // 1. Handle Label
    if let Some(label) = &instr.label {
        if instr.mnemonic == "NOP" && instr.hex.is_empty() {
             output.push_str(&format!("{}: ;\n", label));
             return output;
        }
        output.push_str(&format!("{}: ;\n", label));
    }

    // 2. Handle Instruction Logic
    let logic = match instr.mnemonic.as_str() {
        "L" | "LB" | "LC" | "LCB" | "MOV" | "MOVB" => lift_move(instr),
        "ST" | "STB" => lift_store(instr),
        "ADD" | "ADDB" | "ADC" | "ADCB" => lift_add(instr),
        "SUB" | "SUBB" | "SBC" | "SBCB" => lift_sub(instr),
        "AND" | "ANDB" | "OR" | "ORB" | "XOR" | "XORB" => lift_logic(instr),
        "CMP" | "CMPB" | "CMPC" | "CMPCB" => lift_cmp(instr),
        "J" | "SJ" | "SJNE" | "SJE" => lift_jump(instr),
        "JEQ" | "JE" => lift_cond_jump(instr, "Z"),
        "JNE" => lift_cond_jump(instr, "!Z"),
        "JGE" | "JAE" => lift_cond_jump(instr, "C"),
        "JLT" | "JB" => lift_cond_jump(instr, "!C"),
        "JGT" => lift_cond_jump(instr, "Z == 0 && C == 1"),
        "JLE" => lift_cond_jump(instr, "Z == 1 || C == 0"),
        "JRNZ" => lift_jrnz(instr),
        "RB" => lift_bit_op(instr, "CLR"),
        "SB" => lift_bit_op(instr, "SET"),
        "MB" | "MBR" => lift_move_bit(instr),
        "CLR" | "CLRB" => lift_clr(instr),
        "PUSH" | "PUSHS" | "PUSHU" => lift_push(instr),
        "POP" | "POPS" | "POPU" => lift_pop(instr),
        "NOP" => "/* nop */".to_string(),
        _ => format!("/* UNKNOWN: {} */", instr.mnemonic),
    };

    output.push_str("    ");
    output.push_str(&logic);
    output.push_str(";");
    
    // 3. Add Original Hex as comment for traceability
    // We include the original mnemonic here so we can reconstruct it bit-perfectly even if lifting is ambiguous.
    output.push_str(&format!(" // {:04X} - {} - {}", instr.address, instr.mnemonic, instr.hex));
    
    output
}

fn lift_sub(instr: &Instruction) -> String {
    if instr.operands.len() == 2 {
        let dest = operand_to_c(&instr.operands[0]);
        let src = operand_to_c(&instr.operands[1]);
        format!("{} -= {}", dest, src)
    } else {
        format!("/* INVALID SUB: {} */", instr.mnemonic)
    }
}

fn lift_logic(instr: &Instruction) -> String {
    let op = match instr.mnemonic.as_str() {
        "AND" | "ANDB" => "&=",
        "OR" | "ORB" => "|=",
        "XOR" | "XORB" => "^=",
        _ => "=",
    };
    if instr.operands.len() == 2 {
        let dest = operand_to_c(&instr.operands[0]);
        let src = operand_to_c(&instr.operands[1]);
        format!("{} {} {}", dest, op, src)
    } else {
        format!("/* INVALID LOGIC: {} */", instr.mnemonic)
    }
}

fn lift_jrnz(instr: &Instruction) -> String {
    if instr.operands.len() == 2 {
        let reg = operand_to_c(&instr.operands[0]);
        let label = operand_to_c(&instr.operands[1]);
        format!("if (--{} != 0) goto {}", reg, label)
    } else {
        "/* INVALID JRNZ */".to_string()
    }
}

fn lift_move_bit(instr: &Instruction) -> String {
    if instr.operands.len() == 2 {
        let dest = operand_to_c(&instr.operands[0]);
        let src = operand_to_c(&instr.operands[1]);
        format!("{} = bit({})", dest, src)
    } else {
        "/* INVALID MB */".to_string()
    }
}

fn lift_push(instr: &Instruction) -> String {
    if let Some(op) = instr.operands.first() {
        format!("push({})", operand_to_c(op))
    } else {
        "/* INVALID PUSH */".to_string()
    }
}

fn lift_pop(instr: &Instruction) -> String {
    if let Some(op) = instr.operands.first() {
        format!("{} = pop()", operand_to_c(op))
    } else {
        "/* INVALID POP */".to_string()
    }
}

fn lift_move(instr: &Instruction) -> String {
    if instr.operands.len() == 2 {
        let dest = operand_to_c(&instr.operands[0]);
        let src = operand_to_c(&instr.operands[1]);
        format!("{} = {}", dest, src)
    } else {
        format!("/* INVALID MOVE: {} */", instr.mnemonic)
    }
}

fn lift_store(instr: &Instruction) -> String {
    if instr.operands.len() == 2 {
        let src = operand_to_c(&instr.operands[0]);
        let dest = operand_to_c(&instr.operands[1]);
        format!("{} = {}", dest, src)
    } else {
        format!("/* INVALID STORE: {} */", instr.mnemonic)
    }
}

fn lift_bit_op(instr: &Instruction, op_type: &str) -> String {
    if instr.operands.len() == 1 {
        let op = operand_to_c(&instr.operands[0]);
        format!("bit_{}({})", op_type.to_lowercase(), op)
    } else {
        format!("/* INVALID BIT OP: {} */", instr.mnemonic)
    }
}

fn lift_clr(instr: &Instruction) -> String {
    if let Some(op) = instr.operands.first() {
        format!("{} = 0", operand_to_c(op))
    } else {
        "/* INVALID CLR */".to_string()
    }
}

fn lift_add(instr: &Instruction) -> String {
    if instr.operands.len() == 2 {
        let dest = operand_to_c(&instr.operands[0]);
        let src = operand_to_c(&instr.operands[1]);
        format!("{} += {}", dest, src)
    } else {
        format!("/* INVALID ADD: {} */", instr.mnemonic)
    }
}

fn lift_cmp(instr: &Instruction) -> String {
    if instr.operands.len() == 2 {
        let op1 = operand_to_c(&instr.operands[0]);
        let op2 = operand_to_c(&instr.operands[1]);
        format!("cmp({}, {})", op1, op2)
    } else {
        format!("/* INVALID CMP: {} */", instr.mnemonic)
    }
}

fn lift_jump(instr: &Instruction) -> String {
    if let Some(Operand::Label(l)) = instr.operands.first() {
        format!("goto {}", l)
    } else {
        "/* INVALID JUMP */".to_string()
    }
}

fn lift_cond_jump(instr: &Instruction, condition: &str) -> String {
    if let Some(Operand::Label(l)) = instr.operands.first() {
        format!("if ({}) goto {}", condition, l)
    } else {
        "/* INVALID COND JUMP */".to_string()
    }
}

fn operand_to_c(op: &Operand) -> String {
    match op {
        Operand::Immediate(i) => format!("0x{:X}", i),
        Operand::Register(r) => match r {
            Register::A => "ACC".to_string(),
            Register::R(n) => format!("r{}", n),
            Register::ER(n) => format!("er{}", n),
            Register::X1 => "X1".to_string(),
            Register::X2 => "X2".to_string(),
            Register::DP => "DP".to_string(),
            Register::PSW => "PSW".to_string(),
            Register::LRB => "LRB".to_string(),
            Register::USP => "USP".to_string(),
            Register::SSP => "SSP".to_string(),
            Register::SFR(name) => name.clone(),
        },
        Operand::Bit(r, bit) => format!("{}.{}", operand_to_c(&Operand::Register(r.clone())), bit),
        Operand::Indexed(reg, offset) => {
            let reg_name = match reg {
                Register::X1 => "X1",
                Register::X2 => "X2",
                Register::DP => "DP",
                Register::USP => "USP",
                _ => "UNK",
            };
            if *offset == 0 {
                format!("[{}]", reg_name)
            } else {
                format!("0x{:X}[{}]", offset, reg_name)
            }
        },
        Operand::OffsetAddress(addr) => format!("off(0x{:X})", addr),
        Operand::Address(addr) => format!("mem(0x{:X})", addr),
        Operand::Label(l) => l.clone(),
    }
}
