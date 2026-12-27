use crate::{names::MnemonicName, parser::*};

#[derive(Debug, PartialEq)]
pub struct Assembler {
    pub lines: Vec<Line>,

    pub bytestream: Vec<u8>,

    pub index: usize,

    pub elf_header: Vec<u8>,
    pub text: Vec<u8>,
    pub data: Vec<u8>,
    pub symtab: Vec<u8>,
    pub strtab: Vec<u8>,
    pub rela_text: Vec<u8>,
    pub shstrtab: Vec<u8>,
    pub section_header_table: Vec<u8>,

    pub padding: usize,
}

mod size {
    pub const ELF_HEADER: usize = 64;
    pub const SHSTRTAB: usize = 28;
    pub const SECTION_HEADER_TABLE: usize = 64;
}

mod sh_type {
    pub const PROGBITS: u32 = 1;
    pub const NOBITS: u32 = 8;
    pub const STARTAB: u32 = 3;
}

mod sh_flags {
    pub const W: u64 = 1;
    pub const A: u64 = 2;
    pub const X: u64 = 4;
}

pub fn gen_elf_header(e_shoff: u64, e_shnum: u16, e_shstrndx: u16) -> Vec<u8> {
    let mut stream = Vec::new();

    #[rustfmt::skip]
    stream.append(&mut vec![
        0x7Fu8, 0x45u8, 0x4Cu8, 0x46u8,    0x02u8, 0x01u8, 0x01u8, 0x00u8,    0x00u8, 0x00u8, 0x00u8, 0x00u8,    0x00u8, 0x00u8, 0x00u8, 0x00u8,
        0x01u8, 0x00u8, 0x3Eu8, 0x00u8,    0x01u8, 0x00u8, 0x00u8, 0x00u8,    0x00u8, 0x00u8, 0x00u8, 0x00u8,    0x00u8, 0x00u8, 0x00u8, 0x00u8,
        0x00u8, 0x00u8, 0x00u8, 0x00u8,    0x00u8, 0x00u8, 0x00u8, 0x00u8,
    ]);
    stream.extend(e_shoff.to_le_bytes());

    #[rustfmt::skip]
    stream.append(&mut vec![
        0x00u8, 0x00u8, 0x00u8, 0x00u8,    0x40u8, 0x00u8, 0x00u8, 0x00u8,    0x00u8, 0x00u8, 0x40u8, 0x00u8,
    ]);

    stream.extend(e_shnum.to_le_bytes());
    stream.extend(e_shstrndx.to_le_bytes());

    stream
}

pub fn gen_zero_padding(size: usize) -> Vec<u8> {
    b"\0".repeat(size).to_vec()
}

pub fn gen_section_header_table(
    sh_name: u32,
    sh_type: u32,
    sh_flags: u64,
    sh_offset: u64,
    sh_size: u64,
    sh_addralign: u64,
) -> Vec<u8> {
    let mut stream = Vec::new();

    stream.extend(sh_name.to_le_bytes());
    stream.extend(sh_type.to_le_bytes());
    stream.extend(sh_flags.to_le_bytes());
    stream.extend(gen_zero_padding(8));
    stream.extend(sh_offset.to_le_bytes());
    stream.extend(sh_size.to_le_bytes());
    stream.extend(gen_zero_padding(8));
    stream.extend(sh_addralign.to_le_bytes());
    stream.extend(gen_zero_padding(8));

    stream
}

pub fn overwrite(index: usize, target: &mut [u8], source: &[u8]) {
    target[index..index + source.len()].copy_from_slice(source);
}

impl Assembler {
    pub fn from(lines: Vec<Line>) -> Self {
        Self {
            lines,
            bytestream: Vec::new(),
            index: 0,
            elf_header: Vec::new(),
            text: Vec::new(),
            data: Vec::new(),
            symtab: Vec::new(),
            strtab: Vec::new(),
            rela_text: Vec::new(),
            shstrtab: Vec::new(),
            section_header_table: Vec::new(),
            padding: 0,
        }
    }

    pub fn hanle_instruction(&mut self, mnemonic: &MnemonicName, operand_list: &Vec<OperandType>) {
        match mnemonic {
            MnemonicName::Nop => {
                self.text.extend([0x90u8]);
            }

            MnemonicName::Ret => {
                self.text.extend([0xC3u8]);
            }

            MnemonicName::Mov => {}

            _ => (),
        }
    }

    pub fn handle_line(&mut self) -> Vec<u8> {
        for line in std::mem::take(&mut self.lines) {
            let label = &line.label;
            let statement = &line.statement;

            match statement {
                StatementType::Instruction(instruction) => {
                    if instruction.rep {
                    } else {
                        let mnemonic = &instruction.mnemonic;
                        let operand_list = &instruction.operand_list;
                        self.hanle_instruction(mnemonic, operand_list);
                    }
                }
                StatementType::Directive(directive) => {}
                StatementType::None => {}
            }
        }

        self.assemble()
    }

    pub fn assemble(&mut self) -> Vec<u8> {
        let mut out_stream = Vec::new();

        self.shstrtab
            .extend(b"\0.shstrtab\0.text\0.data\0.bss\0");

        self.elf_header = vec![0x00u8; size::ELF_HEADER];
        let mut e_shoff = 0;

        out_stream.extend(&self.elf_header);
        e_shoff += self.elf_header.len();

        out_stream.extend(&self.text);
        e_shoff += self.text.len();

        out_stream.extend(&self.data);
        e_shoff += self.data.len();

        out_stream.extend(&self.shstrtab);
        e_shoff += self.shstrtab.len();

        let padding_first = if e_shoff % 8 == 0 { 0 } else { 8 - e_shoff % 8 };
        out_stream.extend(gen_zero_padding(padding_first));
        e_shoff += padding_first;

        // NULL
        out_stream.extend(gen_section_header_table(0, 0, 0, 0, 0, 0));
        let mut offset = size::SECTION_HEADER_TABLE as u64;

        // .text
        out_stream.extend(gen_section_header_table(
            11,
            sh_type::PROGBITS,
            sh_flags::A + sh_flags::X,
            offset,
            self.text.len() as u64,
            1,
        ));
        offset += self.text.len() as u64;

        // .data
        out_stream.extend(gen_section_header_table(
            17,
            sh_type::PROGBITS,
            sh_flags::W + sh_flags::A,
            offset,
            self.data.len() as u64,
            1,
        ));
        offset += self.data.len() as u64;

        // .bss
        out_stream.extend(gen_section_header_table(
            23,
            sh_type::NOBITS,
            sh_flags::W + sh_flags::A,
            offset,
            0,
            1,
        ));
        offset += 0;

        // .shstrtab
        out_stream.extend(gen_section_header_table(
            1,
            sh_type::STARTAB,
            0,
            offset,
            size::SHSTRTAB as u64,
            1,
        ));

        self.elf_header = gen_elf_header(e_shoff as u64, 5, 4);

        overwrite(0, &mut out_stream, &self.elf_header);

        out_stream
    }
}
