// Copyright 2018-2024 the Deno authors. All rights reserved. MIT license.

use super::{Context, LintRule};
use crate::handler::{Handler, Traverse};
use crate::Program;
use deno_ast::view::{TsAsExpr, TsTypeAssertion};
use deno_ast::SourceRanged;

#[derive(Debug)]
pub struct NoTypeAssertion;

const CODE: &str = "no-type-assertion";
const MESSAGE: &str = "Type assertion is not allowed";

impl LintRule for NoTypeAssertion {
  fn code(&self) -> &'static str {
    CODE
  }

  fn lint_program_with_ast_view(
    &self,
    context: &mut Context,
    program: Program,
  ) {
    NoTypeAssertionHandler.traverse(program, context);
  }
}

struct NoTypeAssertionHandler;

impl Handler for NoTypeAssertionHandler {
  fn ts_as_expr(&mut self, as_expr: &TsAsExpr, ctx: &mut Context) {
    ctx.add_diagnostic(as_expr.range(), CODE, MESSAGE);
  }

  fn ts_type_assertion(
    &mut self,
    type_assertion: &TsTypeAssertion,
    ctx: &mut Context,
  ) {
    ctx.add_diagnostic(type_assertion.range(), CODE, MESSAGE);
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn no_type_assertion_valid() {
    assert_lint_ok! {
      NoTypeAssertion,
      "const foo: string = 'bar';",
      "const foo = 'bar';",
      "function foo(x: number): number { return x; }",
      "const colors = ['red', 'blue'] as const;", // 'as const' is allowed
      "const result = [{ kind: 'circle', radius: 100 }] as const;",
    };
  }

  #[test]
  fn no_type_assertion_invalid() {
    assert_lint_err! {
      NoTypeAssertion,
      "const foo = 'bar' as string;": [
      {
        col: 12,
        message: MESSAGE,
      }],
      "const foo = <string>'bar';": [
      {
        col: 12,
        message: MESSAGE,
      }],
      "const a = x as string, b = y as number;": [
      {
        col: 10,
        message: MESSAGE,
      },
      {
        col: 27,
        message: MESSAGE,
      }],
      "const foo = (x as string) as any;": [
      {
        col: 12,
        message: MESSAGE,
      },
      {
        col: 13,
        message: MESSAGE,
      }],
      "foo(bar as string);": [
      {
        col: 4,
        message: MESSAGE,
      }],
      "function foo() { return x as number; }": [
      {
        col: 24,
        message: MESSAGE,
      }],
      "const result = [{ kind: 'circle' as string }] as const;": [
      {
        col: 24,
        message: MESSAGE,
      }],
    }
  }
}
