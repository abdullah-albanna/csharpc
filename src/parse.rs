use std::collections::HashMap;

use crate::{
    ast::{Ast, Expr, Item, Operation},
    lexi::DataType,
};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct IdentValue {
    value: Expr,
    data_type: DataType,
}

#[derive(Debug, Clone, Default)]
pub struct Parser {
    vars: HashMap<String, IdentValue>,
}

#[derive(Debug, Clone)]
pub enum LLVMAction {
    Print { msg: String, length: u64 },
    DefineVar { name: String, value: String },
}

impl Parser {
    fn analyze_local_number(value: &Expr) -> Result<(), String> {
        match value {
            Expr::Number(_) => Ok(()),
            Expr::Binary { left, right, .. } => {
                Self::analyze_local_number(left)?;
                Self::analyze_local_number(right)?;

                Ok(())
            }
            _ => Err("you must asign a number".into()),
        }
    }

    fn analyze_local_string(value: &Expr) -> Result<(), String> {
        match value {
            Expr::String(_) => Ok(()),
            Expr::Binary { left, op, right } => {
                if !matches!(op, Operation::Add) {
                    return Err("you can only add strings toghter".into());
                }

                Self::analyze_local_string(left)?;
                Self::analyze_local_string(right)?;

                Ok(())
            }
            _ => Err("you must asign a number".into()),
        }
    }

    fn analyze_local(&mut self, local_ast: &Item) -> Result<(), String> {
        let Item::Local {
            name,
            data_type,
            value,
        } = local_ast
        else {
            panic!("this shouldn't happen");
        };

        match data_type {
            DataType::Int => Self::analyze_local_number(value)?,
            DataType::String => Self::analyze_local_string(value)?,
        };

        self.vars.entry(name.clone()).insert_entry(IdentValue {
            value: value.clone(),
            data_type: data_type.clone(),
        });
        Ok(())
    }

    fn analyze_print_vars(&mut self, msg: &Expr) -> Result<(), String> {
        match msg {
            Expr::String(_) | Expr::Number(_) => Ok(()),
            Expr::Binary { left, op, right } => {
                self.analyze_print_vars(left)?;
                self.analyze_print_vars(right)?;
                Ok(())
            }
            Expr::Ident(var_name) => {
                if !self.vars.contains_key(var_name) {
                    return Err(format!("undefined variable: `{var_name}`"));
                }

                Ok(())
            }
        }
    }

    fn analyze_print(&mut self, print_ast: &Item) -> Result<(), String> {
        let Item::Print { newline, msg } = print_ast else {
            panic!("this shouldn't happen");
        };

        if matches!(msg, Expr::Ident(_) | Expr::Binary { .. }) {
            self.analyze_print_vars(msg)?;
        }

        Ok(())
    }

    pub fn analyze(&mut self, ast: &Ast) -> Result<(), String> {
        for item in &ast.items {
            match item {
                local @ Item::Local { .. } => self.analyze_local(local)?,
                print @ Item::Print { .. } => self.analyze_print(print)?,
            }
        }
        Ok(())
    }
}

impl Parser {
    fn eval_expr(&self, expr: &Expr, data_type: &DataType) -> Result<String, String> {
        match expr {
            Expr::Number(n) => Ok(n.to_string()),
            Expr::Ident(var_name) => {
                let var = self
                    .vars
                    .get(var_name.as_str())
                    .ok_or(format!("undefined variable: `{var_name}`"))?;

                self.eval_expr(&var.value, data_type)
            }
            Expr::String(s) => Ok(s.to_string()),
            Expr::Binary { left, op, right } => {
                let left_value = self.eval_expr(left, data_type)?;
                let right_value = self.eval_expr(right, data_type)?;

                let to_number = |s: String| {
                    s.parse::<i64>()
                        .map_err(|e| format!("unable to parse number: {e}"))
                };

                match (op, data_type) {
                    (Operation::Add, DataType::Int) => {
                        Ok((to_number(left_value)? + to_number(right_value)?).to_string())
                    }
                    (Operation::Add, DataType::String) => Ok(left_value + &right_value),

                    (Operation::Sub, DataType::Int) => {
                        Ok((to_number(left_value)? - to_number(right_value)?).to_string())
                    }

                    (Operation::Mult, DataType::Int) => {
                        Ok((to_number(left_value)? * to_number(right_value)?).to_string())
                    }

                    (Operation::Div, DataType::Int) => {
                        Ok((to_number(left_value)? - to_number(right_value)?).to_string())
                    }

                    (operation, dt_ty) => {
                        panic!("tried to use `{operation:?}` on {dt_ty:?}")
                    }
                }
            }
        }
    }

    fn parse_local(&self, local_ast: &Item) -> Result<LLVMAction, String> {
        let Item::Local {
            name,
            data_type,
            value,
        } = local_ast
        else {
            panic!("this shouldn't happen");
        };

        let evaled_value = self.eval_expr(value, data_type)?;

        Ok(LLVMAction::DefineVar {
            name: name.clone(),
            value: evaled_value,
        })
    }

    fn get_first_element_data_type(&self, expr: &Expr) -> Option<DataType> {
        match expr {
            Expr::Number(_) => Some(DataType::Int),
            Expr::String(_) => Some(DataType::String),
            Expr::Ident(var) => self
                .vars
                .get(var.as_str())
                .map(|var_value| var_value.data_type.clone()),
            Expr::Binary { left, .. } => self.get_first_element_data_type(left),
        }
    }

    fn parse_print(&self, print_ast: &Item) -> Result<LLVMAction, String> {
        let Item::Print { newline, msg } = print_ast else {
            panic!("this shouldn't happen");
        };

        let first_element_data_type = self
            .get_first_element_data_type(msg)
            .ok_or("was not able to find the first element in the expresion".to_string())?;

        let evaled_msg = self.eval_expr(msg, &first_element_data_type)?;
        let mut msg_len = evaled_msg.len();

        let evaled_formated_msg = if *newline {
            // one for the newline
            msg_len += 1;

            evaled_msg + "\n\n"
        } else {
            evaled_msg
        };

        Ok(LLVMAction::Print {
            msg: evaled_formated_msg,
            length: msg_len as u64,
        })
    }

    pub fn parse(&mut self, ast: &Ast) -> Result<Vec<LLVMAction>, String> {
        let mut llvm_actions = Vec::new();
        for item in &ast.items {
            match item {
                local @ Item::Local { .. } => llvm_actions.push(self.parse_local(local)?),
                print @ Item::Print { .. } => llvm_actions.push(self.parse_print(print)?),
            }
        }

        Ok(llvm_actions)
    }
}
