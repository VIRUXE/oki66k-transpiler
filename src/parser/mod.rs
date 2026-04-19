use regex::Regex;
use lazy_static::lazy_static;
use crate::{Instruction, Operand, Register};

lazy_static! {
    static ref LINE_RE: Regex = Regex::new(r"(?x)
        ^(?P<label>[a-zA-Z0-9_]+:)?
        \s*(?P<mnemonic>[A-Z]+[0-7]?)
        \s*(?P<operands>[^;]*)?
        ;\s*(?P<address>[0-9A-F]{4})
        \s+(?P<flags>[0-9\s?]{1,10})
        \s+(?P<hex>[0-9A-F]+)$
    ").unwrap();

    // Regex to match our lifted C: [label:] ; or [code]; // [addr] - [mnemonic] - [hex]
    static ref C_LABEL_RE: Regex = Regex::new(r"^(?P<label>[a-zA-Z0-9_]+): ;$").unwrap();
    static ref C_CODE_RE: Regex = Regex::new(r"(?x)
        ^\s*(?P<code>.*?);
        \s*//\s*(?P<address>[0-9A-F]+)
        \s*-\s*(?P<mnemonic>[A-Z0-9]+)
        \s*-\s*(?P<hex>[0-9A-F]+)$
    ").unwrap();
}

pub fn parse_c_line(line: &str) -> Option<Instruction> {
    if let Some(caps) = C_LABEL_RE.captures(line) {
        return Some(Instruction {
            label: Some(caps.name("label").unwrap().as_str().to_string()),
            mnemonic: "NOP".to_string(),
            operands: vec![],
            address: 0,
            hex: "".to_string(),
            comment: None,
        });
    }

    if let Some(caps) = C_CODE_RE.captures(line) {
        let _code = caps.name("code").unwrap().as_str().trim();
        let mnemonic = caps.name("mnemonic").unwrap().as_str().to_string();
        let hex = caps.name("hex").unwrap().as_str().to_string();
        let address = u16::from_str_radix(caps.name("address").unwrap().as_str(), 16).unwrap_or(0);

        // For "Full Retard" bit-perfect round-trip:
        // We can actually re-disassemble the hex OR we can just carry the mnemonic
        // and a special "reconstruct from hex" flag. 
        // But the user wants to EDIT the C. 
        
        // If the mnemonic is NOP, we return a NOP with the hex.
        // For now, let's just use the mnemonic from the comment.
        return Some(Instruction {
            label: None,
            mnemonic,
            operands: vec![], // We'll need a way to re-parse operands from C code if we want to support edits.
            address,
            hex,
            comment: None,
        });
    }
    None
}

pub fn parse_line(line: &str) -> Option<Instruction> {
    if let Some(caps) = LINE_RE.captures(line) {
        let label = caps.name("label").map(|l| l.as_str().trim_end_matches(':').to_string());
        let mnemonic = caps.name("mnemonic").unwrap().as_str().to_string();
        let ops_str = caps.name("operands").map(|o| o.as_str().trim()).unwrap_or("");
        let address = u16::from_str_radix(caps.name("address").unwrap().as_str(), 16).unwrap_or(0);
        let hex = caps.name("hex").unwrap().as_str().to_string();

        let operands = parse_operands(ops_str);

        Some(Instruction {
            label,
            mnemonic,
            operands,
            address,
            hex,
            comment: None,
        })
    } else {
        None
    }
}

fn parse_operands(s: &str) -> Vec<Operand> {
    if s.is_empty() { return vec![]; }
    s.split(',')
        .map(|part| part.trim())
        .map(parse_single_operand)
        .collect()
}

fn parse_single_operand(s: &str) -> Operand {
    let s = s.trim();
    
    // 1. Bit addressing: x.n or off(x).n
    if s.contains('.') {
        let parts: Vec<&str> = s.split('.').collect();
        if parts.len() == 2 {
            let bit = parts[1].parse::<u8>().unwrap_or(0);
            let base = parse_single_operand(parts[0]);
            if let Operand::Register(r) = base {
                return Operand::Bit(r, bit);
            }
            // For now, if it's not a register, we'll wrap it in a special case
            // In a full implementation, we'd have a BitAddr(Base, bit)
        }
    }

    // 2. Indexed: [X1], [X2], [DP]
    if s.contains('[') && s.ends_with(']') {
        let start_bracket = s.find('[').unwrap();
        let prefix = &s[..start_bracket];
        let reg_name = &s[start_bracket + 1..s.len() - 1];
        let reg = match reg_name {
            "X1" => Register::X1,
            "X2" => Register::X2,
            "DP" => Register::DP,
            "USP" => Register::USP,
            _ => Register::SFR(reg_name.to_string()),
        };

        if prefix.is_empty() {
            return Operand::Indexed(reg, 0);
        } else {
            // Handle numeric or label prefix
            let offset = if prefix.contains("h") {
                i32::from_str_radix(prefix.trim_end_matches('h'), 16).unwrap_or(0)
            } else {
                prefix.parse().unwrap_or(0)
            };
            return Operand::Indexed(reg, offset);
        }
    }

    // 3. Offset Addressing: off(addr)
    if s.starts_with("off(") && s.ends_with(')') {
        let addr_str = &s[4..s.len() - 1];
        let addr = if addr_str.contains("h") {
            u16::from_str_radix(addr_str.trim_end_matches('h'), 16).unwrap_or(0)
        } else {
            addr_str.parse().unwrap_or(0)
        };
        return Operand::OffsetAddress(addr);
    }

    // 4. Standard primitives
    if s.starts_with('#') {
        let val_str = s.trim_start_matches('#');
        let val = if val_str.ends_with('h') {
            i32::from_str_radix(val_str.trim_end_matches('h'), 16).unwrap_or(0)
        } else {
            val_str.parse().unwrap_or(0)
        };
        Operand::Immediate(val)
    } else if s.starts_with("label_") {
        Operand::Label(s.to_string())
    } else if s == "A" {
        Operand::Register(Register::A)
    } else if s == "X1" {
        Operand::Register(Register::X1)
    } else if s == "X2" {
        Operand::Register(Register::X2)
    } else if s == "DP" {
        Operand::Register(Register::DP)
    } else if s == "PSW" {
        Operand::Register(Register::PSW)
    } else if s == "LRB" {
        Operand::Register(Register::LRB)
    } else if s == "USP" {
        Operand::Register(Register::USP)
    } else if s == "SSP" {
        Operand::Register(Register::SSP)
    } else if s.starts_with("r") && s.len() == 2 {
        let n = s[1..2].parse().unwrap_or(0);
        Operand::Register(Register::R(n))
    } else if s.starts_with("er") && s.len() == 3 {
        let n = s[2..3].parse().unwrap_or(0);
        Operand::Register(Register::ER(n))
    } else {
        // Assume it's an SFR or Address
        if s.chars().all(|c| c.is_ascii_hexdigit()) && s.len() > 1 {
             Operand::Address(u16::from_str_radix(s, 16).unwrap_or(0))
        } else {
             Operand::Register(Register::SFR(s.to_string()))
        }
    }
}
