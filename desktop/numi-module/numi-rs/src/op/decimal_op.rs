use crate::eval_context::DataContext;
use crate::op::BinaryOp;
use crate::unit_converter::UnitConverter;
use crate::Value;
use num_traits::ToPrimitive;
use rust_decimal::MathematicalOps;
use rust_decimal_macros::dec;
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Default)]
pub struct DecimalOp {
  pub converter: Rc<RefCell<UnitConverter>>,
}

impl DecimalOp {
  pub fn new(converter: Rc<RefCell<UnitConverter>>) -> Self {
    Self { converter }
  }
}

impl BinaryOp for DecimalOp {
  fn evaluate_op(
    &self,
    op_id: &str,
    left: &Value,
    right: &Value,
    context: &DataContext,
  ) -> Option<Value> {
    let mut l_num = left.number()?;
    let mut r_num = right.number()?;

    // use result value just to carry attributes (i.e. unit), the actual return value
    // will have different number
    let mut result_value = left.clone();

    if let Some(r_unit) = right.unit() {
      if r_unit != "%" {
        result_value = right.clone();
        if let Some(conv_value) = self.converter.borrow().convert(left, right, context) {
          if let Some(conv_num) = conv_value.number() {
            l_num = conv_num;
          }
        }
      }
    }

    if right.unit() == Some("%") {
      if matches!(op_id, "+" | "-") {
        let Some(scaled) = l_num
          .checked_mul(r_num)
          .and_then(|n| n.checked_div(dec!(100)))
        else {
          return Some(Value::with_error());
        };
        r_num = scaled;
      } else if op_id == "*" {
        r_num /= dec!(100);
      }
    }

    let number = match op_id {
      "+" => l_num.checked_add(r_num),
      "-" => l_num.checked_sub(r_num),
      "*" => l_num.checked_mul(r_num),
      "/" => l_num.checked_div(r_num),
      "exp" => l_num.checked_powd(r_num),
      "mod" => l_num.checked_rem(r_num),
      _ => {
        let l_int = l_num.to_isize()?;
        let r_int = r_num.to_isize()?;
        let int = match op_id {
          "and" => Some(l_int & r_int),
          "or" => Some(l_int | r_int),
          "xor" => Some(l_int ^ r_int),
          "lshift" => u32::try_from(r_int)
            .ok()
            .and_then(|shift| l_int.checked_shl(shift)),
          "rshift" => u32::try_from(r_int)
            .ok()
            .and_then(|shift| l_int.checked_shr(shift)),
          _ => return None,
        };
        return Some(int.map_or_else(Value::with_error, |n| result_value.with_int(n)));
      }
    };

    Some(number.map_or_else(Value::with_error, |n| result_value.with_number(n)))
  }
}

#[cfg(test)]
mod decimal_binary_op_test {
  use super::DecimalOp;
  use crate::{eval_context::DataContext, op::BinaryOp, Value};

  #[test]
  fn test_decimal_sum() {
    let op = DecimalOp::default();
    let result = op.evaluate_op(
      "+",
      &Value::default().with_int(1).with_unit("a"),
      &Value::default().with_int(2),
      &DataContext::default(),
    );
    assert_eq!(result.unwrap(), Value::default().with_int(3).with_unit("a"));
  }

  #[test]
  fn test_add_percent() {
    let op = DecimalOp::default();
    let mut p_value = Value::default().with_int(50);
    p_value.add_unit("%");
    let result = op.evaluate_op(
      "+",
      &Value::default().with_int(2),
      &p_value,
      &DataContext::default(),
    );
    assert_eq!(result.unwrap(), Value::default().with_int(3));
  }

  #[test]
  fn test_decimal_sub() {
    let op = DecimalOp::default();
    let result = op.evaluate_op(
      "-",
      &Value::default().with_int(3),
      &Value::default().with_int(2),
      &DataContext::default(),
    );
    assert_eq!(result.unwrap(), Value::default().with_int(1));
  }

  #[test]
  fn test_sub_percent() {
    let op = DecimalOp::default();
    let mut p_value = Value::default().with_int(50);
    p_value.add_unit("%");
    let result = op.evaluate_op(
      "-",
      &Value::default().with_int(2),
      &p_value,
      &DataContext::default(),
    );
    assert_eq!(result.unwrap(), Value::default().with_int(1));
  }

  #[test]
  fn test_div() {
    let op = DecimalOp::default();
    let result = op.evaluate_op(
      "/",
      &Value::default().with_int(6),
      &Value::default().with_int(2),
      &DataContext::default(),
    );
    assert_eq!(result.unwrap(), Value::default().with_int(3));
  }

  #[test]
  fn test_decimal_mul() {
    let op = DecimalOp::default();
    let result = op.evaluate_op(
      "*",
      &Value::default().with_int(2),
      &Value::default().with_int(3),
      &DataContext::default(),
    );
    assert_eq!(result.unwrap(), Value::default().with_int(6));
  }

  #[test]
  fn test_mul_percent() {
    let op = DecimalOp::default();
    let p_value = Value::default().with_int(50).with_unit("%");
    let result = op.evaluate_op(
      "*",
      &Value::default().with_int(2),
      &p_value,
      &DataContext::default(),
    );
    assert_eq!(result.unwrap(), Value::default().with_int(1));
  }

  #[test]
  fn test_exp() {
    let op = DecimalOp::default();
    let result = op.evaluate_op(
      "exp",
      &Value::default().with_int(2),
      &Value::default().with_int(3),
      &DataContext::default(),
    );
    assert_eq!(result.unwrap(), Value::default().with_int(8));
  }

  #[test]
  fn test_rem() {
    let op = DecimalOp::default();
    let result = op.evaluate_op(
      "mod",
      &Value::default().with_int(5),
      &Value::default().with_int(2),
      &DataContext::default(),
    );
    assert_eq!(result.unwrap(), Value::default().with_int(1));
  }

  #[test]
  fn test_bitwise_and() {
    let op = DecimalOp::default();
    let result = op.evaluate_op(
      "and",
      &Value::default().with_int(3),
      &Value::default().with_int(2),
      &DataContext::default(),
    );
    assert_eq!(result.unwrap(), Value::default().with_int(2));
  }
}
