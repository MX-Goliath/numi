use super::Evaluator;
use crate::{eval_context::DataContext, op::*, unit_converter::UnitConverter, Value};
use rust_decimal_macros::dec;
use std::{cell::RefCell, rc::Rc};

pub struct PercentEval {
  binary_op_eval: BinaryOpEvaluator<PercentBinaryOp>,
}

impl PercentEval {
  pub fn new(binary_op: Rc<PercentBinaryOp>) -> Self {
    Self {
      binary_op_eval: BinaryOpEvaluator {
        matcher: Box::new(DecimalOpMatcher::with_ops(vec![
          "of", "on", "off", "aspof", "aspon", "aspoff", "pofw", "ponw", "poffw",
        ])),
        binary_op,
      },
    }
  }
}

impl Evaluator for PercentEval {
  fn evaluate<'a>(
    &self,
    elements: &crate::element_list::ElementList<'a>,
    context: &crate::eval_context::EvalContext,
  ) -> Option<crate::element_list::ElementList<'a>> {
    self.binary_op_eval.evaluate(elements, context)
  }
}

#[derive(Default)]
pub struct PercentBinaryOp {
  converter: Rc<RefCell<UnitConverter>>,
}

impl PercentBinaryOp {
  pub fn new(converter: Rc<RefCell<UnitConverter>>) -> Self {
    Self { converter }
  }
}

impl BinaryOp for PercentBinaryOp {
  fn evaluate_op(
    &self,
    op_id: &str,
    left: &crate::Value,
    right: &crate::Value,
    context: &DataContext,
  ) -> Option<crate::Value> {
    let l_num = left.number()?;
    let r_num = right.number()?;
    let hundred = dec!(100);

    if matches!(op_id, "aspof" | "aspon" | "aspoff") {
      let base = self
        .converter
        .borrow()
        .convert(right, left, context)
        .and_then(|value| value.number())
        .unwrap_or(r_num);
      let part = match op_id {
        "aspon" => l_num.checked_sub(base),
        "aspoff" => base.checked_sub(l_num),
        _ => Some(l_num),
      };
      let number = part
        .and_then(|n| n.checked_div(base))
        .and_then(|n| n.checked_mul(hundred));
      return Some(number.map_or_else(Value::with_error, |n| {
        Value::default().with_number(n).with_unit("%")
      }));
    }

    if left.unit() != Some("%") {
      return None;
    }

    let ratio = l_num / hundred;
    let number = match op_id {
      "of" => ratio.checked_mul(r_num),
      "on" => ratio.checked_mul(r_num).and_then(|n| r_num.checked_add(n)),
      "off" => ratio.checked_mul(r_num).and_then(|n| r_num.checked_sub(n)),
      "pofw" => r_num.checked_div(ratio),
      "ponw" => r_num
        .checked_mul(hundred)
        .and_then(|n| n.checked_div(l_num.checked_add(hundred)?)),
      "poffw" => r_num
        .checked_mul(hundred)
        .and_then(|n| n.checked_div(hundred.checked_sub(l_num)?)),
      _ => return None,
    };
    Some(number.map_or_else(Value::with_error, |n| right.clone().with_number(n)))
  }
}

#[cfg(test)]
mod test {

  use crate::{unit_converter::RatioValueConverter, Value};

  use super::*;

  #[test]
  fn test_percent_of() {
    let percent_op = PercentBinaryOp::default();
    let result = percent_op.evaluate_op(
      "of",
      &Value::default().with_int(50).with_unit("%"),
      &Value::default().with_int(2),
      &DataContext::default(),
    );
    assert_eq!(result.unwrap(), Value::default().with_int(1));
  }

  #[test]
  fn test_percent_on() {
    let op = PercentBinaryOp::default();
    let result = op.evaluate_op(
      "on",
      &Value::default().with_int(50).with_unit("%"),
      &Value::default().with_int(2),
      &DataContext::default(),
    );
    assert_eq!(result.unwrap(), Value::default().with_int(3));
  }

  #[test]
  fn test_percent_off() {
    let op = PercentBinaryOp::default();
    let result = op.evaluate_op(
      "off",
      &Value::default().with_int(25).with_unit("%"),
      &Value::default().with_int(4),
      &DataContext::default(),
    );
    assert_eq!(result.unwrap(), Value::default().with_int(3));
  }

  #[test]
  fn test_as_a_percent_of() {
    let op = PercentBinaryOp::default();
    let result = op.evaluate_op(
      "aspof",
      &Value::default().with_int(1),
      &Value::default().with_int(4),
      &DataContext::default(),
    );
    assert_eq!(
      result.unwrap(),
      Value::default().with_int(25).with_unit("%")
    );
  }

  #[test]
  fn test_as_a_percent_of_with_conv() {
    let mut rconv = RatioValueConverter::default();
    rconv.set_ratio("m", "cm", dec!(100));
    let mut conv = UnitConverter::default();
    conv.add_converter(Box::new(rconv));
    let op = PercentBinaryOp::new(Rc::new(RefCell::new(conv)));
    let result = op.evaluate_op(
      "aspof",
      &Value::default().with_int(5).with_unit("cm"),
      &Value::default().with_int(1).with_unit("m"),
      &DataContext::default(),
    );
    assert_eq!(result.unwrap(), Value::default().with_int(5).with_unit("%"));
  }

  #[test]
  fn test_as_a_percent_on() {
    let op = PercentBinaryOp::default();
    let result = op.evaluate_op(
      "aspon",
      &Value::default().with_int(3),
      &Value::default().with_int(2),
      &DataContext::default(),
    );
    assert_eq!(
      result.unwrap(),
      Value::default().with_int(50).with_unit("%")
    );
  }

  #[test]
  fn test_as_a_percent_off() {
    let op = PercentBinaryOp::default();
    let result = op.evaluate_op(
      "aspoff",
      &Value::default().with_int(1),
      &Value::default().with_int(2),
      &DataContext::default(),
    );
    assert_eq!(
      result.unwrap(),
      Value::default().with_int(50).with_unit("%")
    );
  }

  #[test]
  fn test_percent_of_what_is() {
    let op = PercentBinaryOp::default();
    let result = op.evaluate_op(
      "pofw",
      &Value::default().with_int(50).with_unit("%"),
      &Value::default().with_int(1),
      &DataContext::default(),
    );
    assert_eq!(result.unwrap(), Value::default().with_int(2));
  }

  #[test]
  fn test_percent_on_what_is() {
    let op = PercentBinaryOp::default();
    let result = op.evaluate_op(
      "ponw",
      &Value::default().with_int(50).with_unit("%"),
      &Value::default().with_int(3),
      &DataContext::default(),
    );
    assert_eq!(result.unwrap(), Value::default().with_int(2));
  }

  #[test]
  fn test_percent_off_what_is() {
    let op = PercentBinaryOp::default();
    let result = op.evaluate_op(
      "poffw",
      &Value::default().with_int(50).with_unit("%"),
      &Value::default().with_int(1),
      &DataContext::default(),
    );
    assert_eq!(result.unwrap(), Value::default().with_int(2));
  }
}
