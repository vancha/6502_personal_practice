//https://www.masswerk.at/6502/6502_instruction_set.html#INX
use crate::{
    AddressingMode::{Accumulator, Absolute, Implied, Immediate, ZeroPage, ZeroPageX, ZeroPageY, AbsoluteXIndexed, AbsoluteYIndexed, IndexedIndirect, Indirect,IndirectIndexed, Relative},
    Mnemonic::{ ADC, AND, ASL, BCC, BCS, BEQ, BIT, BMI, BNE, BPL, BRK, BVC, BVS, CLC, CLD, CLI, CLV, CMP, CPX, CPY, DEC, DEX, DEY, EOR, INC,
         INX, INY, JMP, JSR, LDA, LDX, LDY, LSR, NOP, ORA, PHA, PHP, PLA, PLP, ROL, ROR, RTI, RTS, SBC, SEC, SED, SEI, STA, STX, STY, TAX, TAY, TSX, TXA, TXS, TYA  },
};
use std::collections::HashMap;
use std::sync::LazyLock;

//size used for calculation of instruction length
const OPCODE_SIZE: u8 = 1;
//used for both checking if an instruction supports an addressingmode and to get the opcode for one
static OPCODE_MAP: LazyLock<HashMap<(Mnemonic, AddressingMode), u8>> = LazyLock::new(|| {
    HashMap::from([
        //ADC
        ((ADC, Immediate), 0x69),
        ((ADC, ZeroPage), 0x65),
        ((ADC, ZeroPageX), 0x75),
        ((ADC, Absolute), 0x6D),
        ((ADC, AbsoluteXIndexed), 0x7D),
        ((ADC, AbsoluteYIndexed), 0x79),
        ((ADC, IndexedIndirect), 0x61), // (oper,X)
        ((ADC, IndirectIndexed), 0x71), // (oper),Y
        //AND
        ((AND, Immediate), 0x29),
        ((AND, ZeroPage), 0x25),
        ((AND, ZeroPageX), 0x35),
        ((AND, Absolute), 0x2D),
        ((AND, AbsoluteXIndexed), 0x3D),
        ((AND, AbsoluteYIndexed), 0x39),
        ((AND, IndexedIndirect), 0x21), // (oper,X)
        ((AND, IndirectIndexed), 0x31), // (oper),Y
        //ASL
        ((ASL, Accumulator), 0x0a),
        ((ASL, ZeroPage), 0x06),
        ((ASL, ZeroPageX), 0x16),
        ((ASL, Absolute), 0x0e),
        ((ASL, AbsoluteXIndexed), 0x1e),
        //BCC
        ((BCC, Relative), 0x90),
        //BCS
        ((BCS, Relative), 0xB0),
        //BEQ
        ((BEQ, Relative), 0xF0),
        //BIT
        ((BIT, ZeroPage), 0x24),
        ((BIT, Absolute), 0x2C),
        //BMI
        ((BMI, Relative), 0x30),
        //BNE
        ((BNE, Relative), 0xD0),
        //BPL
        ((BPL, Relative), 0x10),
        //BRK
        ((BRK, Implied), 0x00),
        //BVC
        ((BVC, Relative), 0x50),
        //BVS
        ((BVS, Relative), 0x70),
        //CLC
        ((CLC, Implied), 0x18),
        //CLD
        ((CLD, Implied), 0xD8),
        //CLI
        ((CLI, Implied), 0x58),
        //CLV
        ((CLV, Implied), 0xB8),
        //CMP
        ((CMP, Immediate), 0xC9),
        ((CMP, ZeroPage), 0xC5),
        ((CMP, ZeroPageX), 0xD5),
        ((CMP, Absolute), 0xCD),
        ((CMP, AbsoluteXIndexed), 0xDD),
        ((CMP, AbsoluteYIndexed), 0xD9),
        ((CMP, IndexedIndirect), 0xC1), // (oper,X)
        ((CMP, IndirectIndexed), 0xD1), // (oper),Y
        //CPX
        ((CPX, Immediate), 0xE0),
        ((CPX, ZeroPage), 0xE4),
        ((CPX, Absolute), 0xEC),
        //CPY
        ((CPY, Immediate), 0xC0),
        ((CPY, ZeroPage), 0xC4),
        ((CPY, Absolute), 0xCC),
        //DEC
        ((DEC, ZeroPage), 0xC6),
        ((DEC, ZeroPageX), 0xD6),
        ((DEC, Absolute), 0xCE),
        ((DEC, AbsoluteXIndexed), 0xDE),
        //DEX
        ((DEX, Implied), 0xCA),
        //DEY
        ((DEY, Implied), 0x88),
        //EOR
        ((EOR, Immediate), 0x49),
        ((EOR, ZeroPage), 0x45),
        ((EOR, ZeroPageX), 0x55),
        ((EOR, Absolute), 0x4D),
        ((EOR, AbsoluteXIndexed), 0x5D),
        ((EOR, AbsoluteYIndexed), 0x59),
        ((EOR, IndexedIndirect), 0x41), // (oper,X)
        ((EOR, IndirectIndexed), 0x51), // (oper),Y
        //INC
        ((INC, ZeroPage), 0xE6),
        ((INC, ZeroPageX), 0xF6),
        ((INC, Absolute), 0xEE),
        ((INC, AbsoluteXIndexed), 0xFE),
        //INX
        ((INX, Implied), 0xE8),
        //INY
        ((INY, Implied), 0xC8),
        //JMP
        ((JMP, Absolute), 0x4C),
        ((JMP, Indirect), 0x6C),
        //JSR
        ((JSR, Absolute), 0x20),
        //LDA
        ((LDA, Immediate), 0xA9),
        ((LDA, ZeroPage), 0xA5),
        ((LDA, ZeroPageX), 0xB5),
        ((LDA, Absolute), 0xAD),
        ((LDA, AbsoluteXIndexed), 0xBD),
        ((LDA, AbsoluteYIndexed), 0xB9),
        ((LDA, IndexedIndirect), 0xA1),
        ((LDA, IndirectIndexed), 0xB1),
        //LDX
        ((LDX, Immediate), 0xA2),
        ((LDX, ZeroPage), 0xA6),
        ((LDX, ZeroPageY), 0xB6),
        ((LDX, Absolute), 0xAE),
        ((LDX, AbsoluteYIndexed), 0xBE),
        //LDY
        ((LDY, Immediate), 0xA0),
        ((LDY, ZeroPage), 0xA4),
        ((LDY, ZeroPageX), 0xB4),
        ((LDY, Absolute), 0xAC),
        ((LDY, AbsoluteXIndexed), 0xBC),
        //LSR
        ((LSR, Accumulator), 0x4A),
        ((LSR, ZeroPage), 0x46),
        ((LSR, ZeroPageX), 0x56),
        ((LSR, Absolute), 0x4E),
        ((LSR, AbsoluteXIndexed), 0x5E),
        //NOP
        ((NOP, Implied), 0xEA),
        //ORA
        ((ORA, Immediate), 0x09),
        ((ORA, ZeroPage), 0x05),
        ((ORA, ZeroPageX), 0x15),
        ((ORA, Absolute), 0x0D),
        ((ORA, AbsoluteXIndexed), 0x1D),
        ((ORA, AbsoluteYIndexed), 0x19),
        ((ORA, IndexedIndirect), 0x01), // (oper,X)
        ((ORA, IndirectIndexed), 0x11), // (oper),Y
        //PHA
        ((PHA, Implied), 0x48),
        //PHP
        ((PHP, Implied), 0x08),
        //PLA
        ((PLA, Implied), 0x68),
        //PLP
        ((PLP, Implied), 0x28),
        //ROL
        ((ROL, Accumulator), 0x2A),
        ((ROL, ZeroPage), 0x26),
        ((ROL, ZeroPageX), 0x36),
        ((ROL, Absolute), 0x2E),
        ((ROL, AbsoluteXIndexed), 0x3E),
        //ROR
        ((ROR, Accumulator), 0x6A),
        ((ROR, ZeroPage), 0x66),
        ((ROR, ZeroPageX), 0x76),
        ((ROR, Absolute), 0x6E),
        ((ROR, AbsoluteXIndexed), 0x7E),
        //RTI
        ((RTI, Implied), 0x40),
        //RTS
        ((RTS, Implied), 0x60),
        //SBC
        ((SBC, Immediate), 0xE9),
        ((SBC, ZeroPage), 0xE5),
        ((SBC, ZeroPageX), 0xF5),
        ((SBC, Absolute), 0xED),
        ((SBC, AbsoluteXIndexed), 0xFD),
        ((SBC, AbsoluteYIndexed), 0xF9),
        ((SBC, IndexedIndirect), 0xE1), // (oper, X)
        ((SBC, IndirectIndexed), 0xF1), // (oper),Y
        //SEC
        ((SEC, Implied), 0x38),
        //SED
        ((SED, Implied), 0xF8),
        //SEI
        ((SEI, Implied), 0x78),
        //STA
        ((STA, ZeroPage), 0x85),
        ((STA, ZeroPageX), 0x95),
        ((STA, Absolute), 0x8D),
        ((STA, AbsoluteXIndexed), 0x9D),
        ((STA, AbsoluteYIndexed), 0x99),
        ((STA, IndexedIndirect), 0x81),
        ((STA, IndirectIndexed), 0x91),
        //STX
        ((STX, ZeroPage), 0x86),
        ((STX, ZeroPageY), 0x96),
        ((STX, Absolute), 0x8E),
        //STY
        ((STY, ZeroPage), 0x84),
        ((STY, ZeroPageX), 0x94),
        ((STY, Absolute), 0x8C),
        //TAX
        ((TAX, Implied), 0xAA),
        //TAY
        ((TAY, Implied), 0xA8),
        //TSX
        ((TSX, Implied), 0xBA),
        //TXA
        ((TXA, Implied), 0x8A),
        //TXS
        ((TXS, Implied), 0x9A),
        //TYA
        ((TYA, Implied), 0x98),
    ])
});

#[derive(Hash, PartialEq, Eq, Debug, Copy, Clone)]
pub enum Mnemonic {
    ADC,
    AND,
    ASL,
    BCC,
    BCS,
    BEQ,
    BIT,
    BMI,
    BNE,
    BPL,
    BRK,
    BVC,
    BVS,
    CLC,
    CLD,
    CLI,
    CLV,
    CMP,
    CPX,
    CPY,
    DEC,
    DEX,
    DEY,
    EOR,
    INC,
    INX,
    INY,
    JMP,
    JSR,
    LDA,
    LDX,
    LDY,
    LSR,
    NOP,
    ORA,
    PHA,
    PHP,
    PLA,
    PLP,
    ROL,
    ROR,
    RTI,
    RTS,
    SBC,
    SEC,
    SED,
    SEI,
    STA,
    STX,
    STY,
    TAX,
    TAY,
    TSX,
    TXA,
    TXS,
    TYA,
    //This is going to be our fallback, should never be encountered and we should probably panic
    //when it does
}

impl Mnemonic {
    fn from_str(mnemonic: &str) -> Self {
        match mnemonic.trim_ascii().to_ascii_uppercase().as_str() {
            "ADC" => ADC,
            "AND" => AND,
            "ASL" => ASL,
            "BCC" => BCC,
            "BCS" => BCS,
            "BEQ" => BEQ,
            "BIT" => BIT,
            "BMI" => BMI,
            "BNE" => BNE,
            "BPL" => BPL,
            "BRK" => BRK,
            "BVC" => BVC,
            "BVS" => BVS,
            "CLC" => CLC,
            "CLD" => CLD,
            "CLI" => CLI,
            "CLV" => CLV,
            "CMP" => CMP,
            "CPX" => CPX,
            "CPY" => CPY,
            "DEC" => DEC,
            "DEX" => DEX,
            "DEY" => DEY,
            "EOR" => EOR,
            "INC" => INC,
            "INX" => INX,
            "INY" => INY,
            "JMP" => JMP,
            "JSR" => JSR,
            "LDA" => LDA,
            "LDX" => LDX,
            "LDY" => LDY,
            "LSR" => LSR,
            "NOP" => NOP,
            "ORA" => ORA,
            "PHA" => PHA,
            "PHP" => PHP,
            "PLA" => PLA,
            "PLP" => PLP,
            "ROL" => ROL,
            "ROR" => ROR,
            "RTI" => RTI,
            "RTS" => RTS,
            "SBC" => SBC,
            "SEC" => SEC,
            "SED" => SED,
            "SEI" => SEI,
            "STA" => STA,
            "STX" => STX,
            "STY" => STY,
            "TAX" => TAX,
            "TAY" => TAY,
            "TSX" => TSX,
            "TXA" => TXA,
            "TXS" => TXS,
            "TYA" => TYA,
            &_ => panic!("this instruction looks invalid: {mnemonic:?}"),
        }
    }
    fn supports_addressing_mode(self, addressing_mode: AddressingMode) -> bool {
        OPCODE_MAP.contains_key(&(self, addressing_mode))
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Operand {
    Byte(u8),
    Word(u16),
    RelativeLabel(String),
    AbsoluteLabel(String),
}

impl Operand {
    fn from_str(input: &str) -> Self {
        Operand::Byte(u8::from_str_radix(input, 16).unwrap())
    }
    fn to_bytes(&self) -> Vec<u8> {
        match self {
            Operand::Byte(value) => vec![*value],
            Operand::Word(value) => value.to_le_bytes().to_vec(),
            Operand::RelativeLabel(_) | Operand::AbsoluteLabel(_) => panic!("We can not turn Relative addresses into bytes before calculating their actual locations."),
        }
    }
}

#[derive(Hash, Clone, Copy, PartialEq, Eq, Debug)]
pub enum AddressingMode {
    //Written as A, maybe could be implied too?
    Accumulator,
    Absolute,
    AbsoluteXIndexed,
    AbsoluteYIndexed,
    Immediate,
    Implied,
    Indirect,
    //note the difference between these two, likely to cause headache later
    IndexedIndirect, // (oper,X)
    IndirectIndexed, // (oper),Y
    ZeroPage,
    ZeroPageX,
    ZeroPageY,
    Relative,
}

impl AddressingMode {
    fn operand_size(self) -> u8 {
        match self {
            Implied | Accumulator => 0,
            Immediate | ZeroPage | ZeroPageX | ZeroPageY | Relative | IndexedIndirect
            | IndirectIndexed => 1,
            Absolute | AbsoluteXIndexed | AbsoluteYIndexed | Indirect => 2,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
struct Operation {
    mnemonic: Mnemonic,
    opcode: u8,
    addressing_mode: AddressingMode,
    operand: Option<Operand>,
}

impl Operation {
    fn new(
        mnemonic: Mnemonic,
        addressing_mode: AddressingMode,
        opcode: u8,
        operand: Option<Operand>,
    ) -> Self {
        Operation {
            mnemonic,
            opcode,
            addressing_mode,
            operand,
        }
    }

    fn size(&self) -> u8 {
        OPCODE_SIZE + self.addressing_mode.operand_size()
    }
}
#[derive(Debug)]
struct Assembler {
    source: String,
    parsed_source: Vec<Operation>,
}

impl Assembler {
    fn from_string(file_contents: String) -> Self {
        Assembler {
            source: file_contents,
            parsed_source: vec![],
        }
    }

    ///splits into a first and optional second component for further parsing @todo: should panic when invalid
    fn split_line(input_line: &str) -> (Mnemonic, Option<String>) {
        match &input_line.trim_ascii().split_once(char::is_whitespace) {
            None => (Mnemonic::from_str(input_line), None),
            Some((first, rest)) => {
                let mnemonic = Mnemonic::from_str(first);
                (mnemonic, Some(rest.to_string()))
            }
        }
    }
    fn looks_like_label(input: &str) -> bool {
        input.ends_with(':')
    }

    //turns the source code into a vec of Instructions that all have a known size in bytes
    //this is the *first* pass, to be followed by a second pass that turns this into a list of
    //bytes with the correct memory locations
    /*
       UPDATE!
       I understand the idea of a two-pass assembler better now. This is what i should have done:
       in the first pass, i detect if a line contains either a label or an operation (with optional operand),
       but *during* this first pass i could have kept track of the current positions i'm in in memory
       (because knowing the operation and operand means knowing how many bytes are taken up in memory),
       and i could have returned not only the vec of instructions, but *also* a hashmap with the memory locations of every label!

       the end result is that the first pass does the calculation of instruction sizes and keeps track of label locations,
       and the second pass just updates the eventual addresses that still need a value (for example relative addresses or the ones using a label name as argument)

    */
    fn first_pass(&mut self) -> (Vec<Operation>, HashMap<String, usize>) {
        //we need to keep track of where we are in memory, so that we can store the location of every label
        let mut current_memory_cell = 0;
        //and we also need to store the location of every label to store the location of every label.. o.o
        let mut label_locations_in_memory: HashMap<String, usize> = HashMap::new();

        //lets read the assembly code line by line, filtering out the empty strings
        for line in self.source.lines().map(str::trim_ascii).filter(|line| !line.is_empty()) {
            //if the current line does *not* look like a label, try and parse it
            if Assembler::looks_like_label(line) {

                label_locations_in_memory.insert(line.to_string(), current_memory_cell as usize);
            } else {
                
                let (mnemonic, source) = match Assembler::split_line(line) {
                    (mnemonic, Some(source)) => (mnemonic, Some(source)),
                    (mnemonic, None) => (mnemonic, None),
                };

                let (address_mode, operand) = match &source {
                    None => (AddressingMode::Implied, None::<Operand>),
                    Some(_operand) => {
                        //if operand is some, then so is source
                        let source = source.unwrap();
                        match source.as_bytes() {
                            [b'A'] => (Accumulator, None),
                            [b'#', b'$', _, _] => {
                                (Immediate, Some(Operand::from_str(&source[2..])))
                            }
                            [b'#', _, _] | [b'#', _] => {
                                (Immediate, Some(Operand::from_str(&source[1..])))
                            }
                            [b'$', _, _] => {
                                (ZeroPage, Some(Operand::from_str(&source[1..])))
                            }
                            //indexed zero-page paterns can look like this: $80,X (maybe technicall
                            //also like $8, X?)
                            [b'$', _, _, b',', b'X'] => {
                                (ZeroPageX, Some(Operand::from_str(&source[1..3])))
                            }
                            [b'$', _, _, b',', b'Y'] => {
                                (ZeroPageY, Some(Operand::from_str(&source[1..3])))
                            }
                            [b'$', _, _, _, _] => match mnemonic {
                                BCC | BCS | BEQ | BMI | BNE | BPL | BVC | BVS => (
                                    Relative,
                                    Some(Operand::Byte(
                                        u8::from_str_radix(&source[1..3], 16).unwrap(),
                                    )),
                                ),
                                //ADC | AND | ASL | BIT | CMP | CPX | CPY | DEC | EOR | INC | JMP | JSR | LDA | LDX | LDY | LSR | ORA | ROL
                                //| ROR | SBC | STA | STX | STY
                                _ => (
                                    Absolute,
                                    Some(Operand::Word(
                                        u16::from_str_radix(&source[1..5], 16).unwrap(),
                                    )),
                                ),
                            },
                            [b'$', _, _, _, _, b',', b'X'] => (
                                AbsoluteXIndexed,
                                Some(Operand::Word(
                                    u16::from_str_radix(&source[1..5], 16).unwrap(),
                                )),
                            ),
                            [b'$', _, _, _, _, b',', b'Y'] => (
                                AbsoluteYIndexed,
                                Some(Operand::Word(
                                    u16::from_str_radix(&source[1..5], 16).unwrap(),
                                )),
                            ),
                            [b'(', b'$', _, _, b',', b'X', b')'] => (
                                IndexedIndirect,
                                Some(Operand::Byte(
                                    u8::from_str_radix(&source[2..4], 16).unwrap(),
                                )),
                            ),
                            [b'(', b'$', _, _, _, _, b')'] => (
                                Indirect,
                                Some(Operand::Word(
                                    u16::from_str_radix(&source[2..6], 16).unwrap(),
                                )),
                            ),
                            [b'(', b'$', _, _, b')', b',', b'Y'] => (
                                IndirectIndexed,
                                Some(Operand::Byte(
                                    u8::from_str_radix(&source[2..4], 16).unwrap(),
                                )),
                            ),
                            //It is likely that I actually need the instruction here to know if the instruction supports relative or absolute addressing.
                            //A label can be BOTH :S
                            _ => {
                                //lets see what we support:
                                if Mnemonic::supports_addressing_mode(mnemonic, Relative) {
                                    (Relative, Some(Operand::RelativeLabel(source.clone())))
                                } else if Mnemonic::supports_addressing_mode(mnemonic, Absolute) {
                                    (Absolute, Some(Operand::AbsoluteLabel(source.clone())))
                                } else {
                                    panic!(
                                        "{mnemonic:?} seems to have an operand i cannot quite decode: {source:?}")
                                }
                            }
                        }
                    }
                };

                //we can get the opcode from the combination of mnemonic + addressing mode
                let opcode: u8 = match OPCODE_MAP.get(&(mnemonic, address_mode)) {
                    Some(value) => *value,
                    None => panic!("Sorry, no opcode exists for {:?}", (mnemonic, address_mode)),
                };
                let operation = Operation::new(mnemonic, address_mode, opcode, operand);

                current_memory_cell += &operation.size();
                self.parsed_source.push(operation);
            }
        }
        (self.parsed_source.clone(), label_locations_in_memory)
    }

    fn second_pass(
        //&self,
        operations: Vec<Operation>,
        label_locations: &HashMap<String, usize>,
    ) -> Vec<u8> {
        let mut result = vec![];
        for operation in operations {
            result.push(operation.opcode);
            //if there is an operand, we can check if it still needs resolving, or if we can push it to the result as is.
            match &operation.operand {
                //this stores the *distance* to the label,
                Some(Operand::RelativeLabel(label)) => {
                    //this points to the length including the opcode, but we want to add one for the operand were about to add
                    let current_location: usize = (result.len() + 1).try_into().unwrap();
                    let target_location =
                        &label_locations.get(format!("{label}:").as_str()).unwrap();
                    //@TODO: this offset needs to actually be verified... if it does not fall
                    //inside the range of -127 and +128, we should probably panic..
                    /*let offset = match target_location < current_location  {
                        //target comes before, negative offset
                        true => {

                        },
                        //target comes after, positive offset
                        false => {
                            
                        },

                    };*/
                    let offset = (**target_location  - current_location ) as u8;
                    result.push(offset);
                    //please fix this aweful code.. at least it works..
                }
                //Do i need to know if this is a word in size or a byte? or is an absolute address always a word?
                //also it seems this "label" thing refers to an operand..
                Some(Operand::AbsoluteLabel(label)) => {
                    panic!("Absolute stuff doesn't work, but likely it points to a label {} located at {:?}. note, this is the full operationg: {:?}",label, label_locations.get(label.as_str()), operation.clone())
                }
                Some(operand) => {
                    result.extend(operand.to_bytes());
                }
                _ => {}
            }
        }
        result
    }
}

fn main() {
    //Sh assemble into (0600: starting point on skilldrick emulator) a2 08 ca 8e 00 02 e0 03 d0 f8 8e 01 02 00
    let contents = String::from(
        "
    lda #6
    lsr A
    bcc even
    lda #0
    brk
even:
    lda #1
    brk",
    );

    let mut parser = Assembler::from_string(contents);
    let (instructions, label_locations) = parser.first_pass();
    let bytes = Assembler::second_pass(instructions, &label_locations);
    for val in bytes {
        print!(" {val:02x} ");
    }
}

#[cfg(test)]
mod tests {
    use super::{AddressingMode, Assembler, Mnemonic, Operand, Operation};
    use crate::AddressingMode::{Absolute, AbsoluteXIndexed, IndirectIndexed, ZeroPageX};

    #[test]
    fn actually_works() {
        let contents = String::from(
            "   LDX #$08
decrement:
    DEX
    STX $0200
    CPX #$03
    BNE decrement
    STX $0201
    BRK
",
        );

        let mut parser = Assembler::from_string(contents);
        let (instructions, label_locations) = parser.first_pass();
        let bytes = Assembler::second_pass(instructions, &label_locations);
        let expectation =  vec![
                0xa2, 0x08, 0xca, 0x8e, 0x00, 0x02, 0xe0, 0x03, 0xd0, 0xf8, 0x8e, 0x01, 0x02, 0x00
            ];
        println!("{bytes:?},{expectation:?}");
        assert_eq!(
            bytes,
            expectation
        );
    }
    #[test]
    fn another_test() {
        let contents = String::from(
            "
    lda #6
    lsr A
    bcc even
    lda #0
    brk
even:
    lda #1
    brk",
        );
        let mut parser = Assembler::from_string(contents);
        let (instructions, label_locations) = parser.first_pass();
        assert_eq!(
            Assembler::second_pass(instructions, &label_locations),
            vec![0xa9, 0x06, 0x4a, 0x90, 0x03, 0xa9, 0x00, 0x00, 0xa9, 0x01, 0x00]
        );
    }
    #[test] 
    fn parses_offsets() {
        let contents = String::from(
            "
            START:
            LDA #1
            CMP #1
            BEQ START
            "
        );

        let mut parser = Assembler::from_string(contents);
        let (instructions, label_locations) = parser.first_pass();
        let bytes = Assembler::second_pass(instructions, &label_locations);
        assert_eq!(
            bytes,
            vec![0xa9,0x01,0xc9,0x01,0xf0,0xfa]
        );
    }


    #[test]
fn moves_between_registers() {
    let contents = String::from(
        "
        LDA #$42
        TAX
        TAY
        TXA
        TYA
        TSX
        TXS
        BRK
        "
    );

    let mut parser = Assembler::from_string(contents);
    let (instructions, label_locations) = parser.first_pass();
    let bytes = Assembler::second_pass(instructions, &label_locations);
    assert_eq!(
        bytes,
        vec![0xA9, 0x42,0xAA,0xA8, 0x8A, 0x98,0xBA, 0x9A, 0x00,]
    );
}


    fn detects_addressing_modes() {
        let immediate = String::from("LDA #$2A");
        let zeropage = String::from("LDA $80");
        let absolute = String::from("LDA $1234");
        let zeropagex = String::from("LDA $80");
        let absolutexindexed = String::from("LDA $1234,X");
        let absoluteyindexed = String::from("LDA $1234,Y");
        let indexedindirect = String::from("LDA ($80,X)");
        let indirectindexed = String::from("LDA ($80),Y");
        //todo!("correctly interprets where labels in the source point to for jumps")
    }

    fn parses_load_correctly() {
        //Immediate addressing

        /*
        LDA $1234,X ; Load accumulator from absolute,X
        LDA $1234,Y ; Load accumulator from absolute,Y
        LDA ($80,X) ; Load accumulator from indexed indirect
        LDA ($80),Y ; Load accumulator from indirect indexed

        LDX #$2A    ; Load X register with immediate value
        LDX $80     ; Zero page
        LDX $1234   ; Absolute
        LDX $80,Y   ; Zero page,Y
        LDX $1234,Y ; Absolute,Y

        LDY #$2A    ; Load Y register with immediate value
        LDY $80     ; Zero page
        LDY $1234   ; Absolute
        LDY $80,X   ; Zero page,X
        LDY $1234,X ; Absolute,X */
    }
}
