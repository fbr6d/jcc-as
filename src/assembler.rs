use crate::parser::*;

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

impl Assembler {
    pub fn from(lines: Vec<Line>) -> Self {
        Self {
            lines,
            bytestream: Vec::new(),
            index: 0,
        }
    }

    pub fn assemble(&mut self) -> Vec<u8> {
        let mut out_stream = Vec::new();
        let header = gen_elf_header(96, 5, 4);
        out_stream.extend(header);

        let text = vec![0x90u8, 0xc3u8];
        out_stream.extend(text);

        let shstrtab = b"\0.shstrtab\0.text\0.data\0.bss\0";
        out_stream.extend(shstrtab);

        let zero_padding = vec![0x00u8, 0x00u8];
        out_stream.extend(zero_padding);

        out_stream.extend(gen_section_header_table(0, 0, 0, 0, 0, 0));
        out_stream.extend(gen_section_header_table(11, 1, 6, 64, 2, 1));
        out_stream.extend(gen_section_header_table(17, 1, 3, 66, 0, 1));
        out_stream.extend(gen_section_header_table(23, 8, 3, 66, 0, 1));
        out_stream.extend(gen_section_header_table(1, 3, 0, 66, 28, 1));

        out_stream
    }
}
