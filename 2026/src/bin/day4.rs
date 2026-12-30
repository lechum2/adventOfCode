use std::collections::HashMap;

fn main() {
    let barcodes = input_reader::get_input(2026, 3, "\n");
}

fn get_instruction_number(barcode: &str) -> usize {
    let instruction = get_instruction(barcode);
    if instruction.is_empty() {
        return 1;
    }
    instruction.len()
}

fn get_instruction(barcode: &str) -> String {
    let mut instruction: HashMap<i32, char> = HashMap::new();
    let mut index = 0;
    for c in barcode.chars() {
        if c == '?' {
            continue;
        }
        if instruction.contains_value(&c) {
            if instruction.len() == 1 {
                contiue;
            } else {
                if index % instruction.iter().find(predicate) == 0 {
                    continue;
                } else {

                }
            }
        }


        instruction.entry(0).or_insert(c);
        index += 1;
    }
    instruction
}

#[cfg(test)]
mod tests {
    use crate::get_instruction;
    use crate::get_instruction_number;

    #[test]
    fn get_instruction_when_only_one_letter() {
        let result = get_instruction("??b?????");
        assert_eq!(result, "b");
    }

    #[test]
    fn get_instruction_when_only_one_letter_repeated() {
        let result = get_instruction("??b??bb?");
        assert_eq!(result, "b");
    }

    #[test]
    fn get_instruction_when_no_blank_between() {
        let result = get_instruction("??bvr??");
        assert_eq!(result, "bvr");
    }

    #[test]
    fn get_instruction_when_two_letters_repeated() {
        let result = get_instruction("bvbvbvbvbv");
        assert_eq!(result, "bv");
    }

    #[test]
    fn get_instruction_number_when_only_blanks() {
        let result = get_instruction_number("?????");
        assert_eq!(result, 1);
    }

    #[test]
    fn get_instruction_when_letters_split_by_blanks() {
        let result = get_instruction("o??v???y");
        assert_eq!(result, "ovyvo");
    }

    #[test]
    fn get_instruction_when_letters_together_and_split_by_blanks() {
        let result = get_instruction("??bg?v??");
        assert_eq!(result, "bvbg");
    }
}
