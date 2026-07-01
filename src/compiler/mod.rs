use crate::{Instruction, Operand, Register};

pub fn compile_to_asm(instr: &Instruction) -> String {
    let mut output = String::new();

    // 1. Label
    if let Some(label) = &instr.label {
        let clean_label = if label.starts_with("L_") {
            &label[2..]
        } else {
            label
        };
        output.push_str(&format!("{:<15}", format!("{}:", clean_label)));
        if instr.mnemonic == "NOP" && instr.hex.is_empty() {
            return output;
        }
    } else {
        output.push_str(&format!("{:<15}", ""));
    }

    // 2. For bit-perfect round-trip from C, we use the hex if available
    if !instr.hex.is_empty() {
        return format!("{}{}", output, compile_from_hex(&instr.hex));
    }

    // 3. Mnemonic
    output.push_str(&format!("{:<8}", instr.mnemonic));

    // 4. Operands
    let ops: Vec<String> = instr.operands.iter().map(operand_to_asm).collect();
    output.push_str(&ops.join(", "));

    output
}

fn compile_from_hex(hex: &str) -> String {
    let mut bytes = vec![];
    for i in (0..hex.len()).step_by(2) {
        if i + 2 <= hex.len() {
            bytes.push(format!("0{}h", &hex[i..i+2]));
        }
    }
    format!("{:<8}{}", "DB", bytes.join(","))
}

fn operand_to_asm(op: &Operand) -> String {
    match op {
        Operand::Immediate(i) => {
            if *i > 0xFF {
                format!("#0{:04x}h", i)
            } else {
                format!("#0{:02x}h", i)
            }
        },
        Operand::Register(r) => match r {
            Register::A => "A".to_string(),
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
        Operand::Bit(r, bit) => format!("{}.{}", operand_to_asm(&Operand::Register(r.clone())), bit),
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
                format!("0{:x}h[{}]", offset, reg_name)
            }
        },
        Operand::OffsetAddress(addr) => format!("off(0{:x}h)", addr),
        Operand::Address(addr) => format!("0{:x}h", addr),
        Operand::Label(l) => l.clone(),
    }
}
