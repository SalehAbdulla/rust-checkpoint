// Test cases from the official reboot01 / 01-edu `matrix_display_test` suite.
// Same tests the checkpoints run. Execute them locally with: cargo test
#[allow(dead_code)]
mod test_properties {
    use std::fmt::{self, Debug, Display};

    #[derive(Debug, Clone, Copy)]
    pub enum Kind {
        Method,
        Operator,
        Function,
        Value,
    }

    pub struct Inputs<'a>(pub &'a [Input]);

    impl<'a> Display for Inputs<'a> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            for item in self.0.iter().take(self.0.len() - 1) {
                write!(f, "{:?}, ", item)?;
            }
            write!(f, "{:?}", self.0[self.0.len() - 1])
        }
    }

    pub type Input = Box<dyn Debug>;

    #[derive(Debug)]
    pub struct TestProperties {
        pub name: &'static str,
        pub kind: Kind,
    }

    impl TestProperties {
        pub fn assert_with_message<U: std::fmt::Debug + std::cmp::PartialEq>(
            &self,
            inputs: &[Input],
            actual: U,
            expected: U,
        ) {
            let message_name = match (inputs.len(), self.kind) {
                (0, Kind::Function) => format!("{}()", self.name),
                (0, Kind::Value) => format!("{}", self.name),
                (0, _) => String::new(),
                (1, Kind::Method) => format!("{:?}.{}()", inputs[0], self.name),
                (1, Kind::Function) => format!("{}({:?})", self.name, inputs[0]),
                (1, Kind::Operator) => format!("{} {:?}", self.name, inputs[0]),
                (_, Kind::Function) => format!("{}({:?})", self.name, inputs),
                (_, Kind::Operator) => {
                    format!("{:?} {} {}", inputs[0], self.name, Inputs(&inputs[1..]))
                }
                (_, Kind::Method) => {
                    format!("{:?}.{}({})", inputs[0], self.name, Inputs(&inputs[1..]))
                }
                (_, Kind::Value) => {
                    format!("{}.{}", Inputs(&inputs), self.name)
                }
            };
            assert_eq!(
                actual, expected,
                "\n\t`{}` == {:?}, expected == {:?}",
                message_name, actual, expected
            );
        }
    }
}

// Implement the std::fmt::Display trait for a matrix of i32
// using the struct Matrix define the associated function new that
// creates a new Matrix from &[&[i32]]
// After implement the std::fmt::Display trait to print the matrix
// like this

// ```
// (1 2 3)
// (4 5 6)
// (7 8 9)
// ```

use matrix_display::*;

#[cfg(test)]
mod tests {
    use super::test_properties::{Kind, TestProperties};
    use matrix_display::*;

    #[test]
    fn it_works() {
        let matrix = Matrix::new(&[&[1, 2, 3], &[4, 5, 6], &[7, 8, 9]]);
        let display = String::from("(1 2 3)\n(4 5 6)\n(7 8 9)");
        let test = TestProperties {
            kind: Kind::Method,
            name: "to_string",
        };
        test.assert_with_message(&[Box::new(matrix.clone())], matrix.to_string(), display);
    }

    #[test]
    fn test_matrix_col() {
        let matrix = Matrix::new(&[&[1], &[2], &[3]]);
        let display = String::from("(1)\n(2)\n(3)");
        let test = TestProperties {
            kind: Kind::Method,
            name: "to_string",
        };
        test.assert_with_message(&[Box::new(matrix.clone())], matrix.to_string(), display);
    }

    #[test]
    fn test_matrix_row() {
        let matrix = Matrix::new(&[&[1, 2, 3]]);
        let display = String::from("(1 2 3)");
        let test = TestProperties {
            kind: Kind::Method,
            name: "to_string",
        };
        test.assert_with_message(&[Box::new(matrix.clone())], matrix.to_string(), display);
    }

    #[test]
    fn test_m_by_n_matrix() {
        let matrix = Matrix::new(&[&[1, 2, 3, 4, 5], &[6, 7, 8, 9, 10], &[11, 12, 13, 14, 15]]);
        let display = String::from("(1 2 3 4 5)\n(6 7 8 9 10)\n(11 12 13 14 15)");
        let test = TestProperties {
            kind: Kind::Method,
            name: "to_string",
        };
        test.assert_with_message(&[Box::new(matrix.clone())], matrix.to_string(), display);
    }

    #[test]
    fn test_empty_matrix() {
        let matrix = Matrix::new(&[&[]]);
        let display = String::from("()");
        let test = TestProperties {
            kind: Kind::Method,
            name: "to_string",
        };
        test.assert_with_message(&[Box::new(matrix.clone())], matrix.to_string(), display);
    }
}
