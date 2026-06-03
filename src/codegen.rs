use std::collections::HashMap;

use inkwell::builder::Builder;
use inkwell::context::Context;
use inkwell::module::Module;
use inkwell::values::{BasicValueEnum, FunctionValue, PointerValue};

use crate::ast::{BinOp, Expr, FuncDef, Program, Stmt, Type};

pub struct Codegen<'ctx> {
    pub context: &'ctx Context,
    pub module: Module<'ctx>,
    pub builder: Builder<'ctx>,
    locals: HashMap<String, PointerValue<'ctx>>,
    current_return_type: Option<Type>,
}

impl<'ctx> Codegen<'ctx> {
    pub fn new(context: &'ctx Context, module_name: &str) -> Self {
        Self {
            module: context.create_module(module_name),
            builder: context.create_builder(),
            context,
            locals: HashMap::new(),
            current_return_type: None,
        }
    }

    pub fn emit_program(&mut self, program: &Program) {
        self.declare_stdlib();
        for func in &program.functions {
            self.emit_func(func);
        }
    }

    fn declare_stdlib(&self) {
        let void = self.context.void_type();
        let ptr = self.context.ptr_type(inkwell::AddressSpace::default());
        let i64 = self.context.i64_type();

        self.module
            .add_function("btml_print", void.fn_type(&[ptr.into()], false), None);
        self.module
            .add_function("btml_println", void.fn_type(&[ptr.into()], false), None);
        self.module
            .add_function("btml_print_int", void.fn_type(&[i64.into()], false), None);
        self.module
            .add_function("btml_println_int", void.fn_type(&[i64.into()], false), None);
    }

    fn int_type_for(&self, ty: &Type) -> inkwell::types::IntType<'ctx> {
        match ty {
            Type::Void | Type::Str => panic!("{:?} has no int type", ty),
            Type::I8 | Type::U8 => self.context.i8_type(),
            Type::I16 | Type::U16 => self.context.i16_type(),
            Type::I32 | Type::U32 => self.context.i32_type(),
            Type::I64 | Type::U64 | Type::I128 | Type::U128 => self.context.i64_type(),
        }
    }

    fn emit_func(&mut self, func: &FuncDef) {
        let i64_ty = self.context.i64_type();

        let param_types: Vec<inkwell::types::BasicMetadataTypeEnum> =
            func.params.iter().map(|_| i64_ty.into()).collect();

        let llvm_fn: FunctionValue = match &func.return_type {
            Type::Void => {
                let fn_ty = self.context.void_type().fn_type(&param_types, false);
                self.module.add_function(&func.name, fn_ty, None)
            }
            Type::Str => {
                let ptr_ty = self.context.ptr_type(inkwell::AddressSpace::default());
                let fn_ty = ptr_ty.fn_type(&param_types, false);
                self.module.add_function(&func.name, fn_ty, None)
            }
            ty => {
                let ret_ty = self.int_type_for(ty);
                let fn_ty = ret_ty.fn_type(&param_types, false);
                self.module.add_function(&func.name, fn_ty, None)
            }
        };

        let entry = self.context.append_basic_block(llvm_fn, "entry");
        self.builder.position_at_end(entry);
        self.locals.clear();
        self.current_return_type = Some(func.return_type.clone());

        for (i, (param_name, _)) in func.params.iter().enumerate() {
            let llvm_param = llvm_fn.get_nth_param(i as u32).unwrap();
            let alloca = self.builder.build_alloca(i64_ty, param_name).unwrap();
            self.builder.build_store(alloca, llvm_param).unwrap();
            self.locals.insert(param_name.clone(), alloca);
        }

        for stmt in &func.body {
            self.emit_stmt(stmt, llvm_fn);
        }

        if self.needs_terminator() {
            match &func.return_type {
                Type::Void => {
                    self.builder.build_return(None).unwrap();
                }
                Type::Str => {
                    let null = self
                        .context
                        .ptr_type(inkwell::AddressSpace::default())
                        .const_null();
                    self.builder.build_return(Some(&null)).unwrap();
                }
                ty => {
                    let zero = self.int_type_for(ty).const_int(0, false);
                    self.builder.build_return(Some(&zero)).unwrap();
                }
            }
        }
    }

    fn emit_stmt(&mut self, stmt: &Stmt, func: FunctionValue<'ctx>) {
        match stmt {
            Stmt::VarDecl {
                name, type_, init, ..
            } => {
                let alloca = self.build_alloca(func, name);
                self.locals.insert(name.clone(), alloca);
                if let Some(expr) = init {
                    let val = self.emit_expr(expr);
                    self.builder.build_store(alloca, val).unwrap();
                }
                let _ = type_;
            }
            Stmt::ConstDecl {
                name, type_, init, ..
            } => {
                let alloca = self.build_alloca(func, name);
                self.locals.insert(name.clone(), alloca);
                let val = self.emit_expr(init);
                self.builder.build_store(alloca, val).unwrap();
                let _ = type_;
            }
            Stmt::Assign { name, value, .. } => {
                let ptr = *self.locals.get(name).expect("undefined variable");
                let val = self.emit_expr(value);
                self.builder.build_store(ptr, val).unwrap();
            }
            Stmt::Ret(expr) => {
                let ret_ty = self
                    .current_return_type
                    .clone()
                    .expect("ret outside function");
                match &ret_ty {
                    Type::Void => panic!("ret in void function"),
                    Type::Str => {
                        let val = self.emit_expr(expr);
                        self.builder.build_return(Some(&val)).unwrap();
                    }
                    ty => {
                        let val = self.emit_expr(expr).into_int_value();
                        let target = self.int_type_for(ty);
                        let cast = if val.get_type() == target {
                            val
                        } else {
                            self.builder
                                .build_int_truncate_or_bit_cast(val, target, "ret_cast")
                                .unwrap()
                        };
                        self.builder.build_return(Some(&cast)).unwrap();
                    }
                }
            }
            Stmt::Expression(expr) => {
                self.emit_expr(expr);
            }
            Stmt::If {
                condition,
                then_body,
                else_body,
            } => {
                self.emit_if(condition, then_body, else_body.as_deref(), func);
            }
            Stmt::While { condition, body } => {
                self.emit_while(condition, body, func);
            }
        }
    }

    fn emit_if(
        &mut self,
        condition: &Expr,
        then_body: &[Stmt],
        else_body: Option<&[Stmt]>,
        func: FunctionValue<'ctx>,
    ) {
        let cond_val = self.emit_expr(condition).into_int_value();
        let cond_i1 = self
            .builder
            .build_int_compare(
                inkwell::IntPredicate::NE,
                cond_val,
                self.context.i64_type().const_int(0, false),
                "cond",
            )
            .unwrap();

        let then_bb = self.context.append_basic_block(func, "then");
        let else_bb = self.context.append_basic_block(func, "else");
        let merge_bb = self.context.append_basic_block(func, "merge");

        self.builder
            .build_conditional_branch(cond_i1, then_bb, else_bb)
            .unwrap();

        self.builder.position_at_end(then_bb);
        for s in then_body {
            self.emit_stmt(s, func);
        }
        if self.needs_terminator() {
            self.builder.build_unconditional_branch(merge_bb).unwrap();
        }

        self.builder.position_at_end(else_bb);
        if let Some(body) = else_body {
            for s in body {
                self.emit_stmt(s, func);
            }
        }
        if self.needs_terminator() {
            self.builder.build_unconditional_branch(merge_bb).unwrap();
        }

        self.builder.position_at_end(merge_bb);
    }

    fn emit_while(&mut self, condition: &Expr, body: &[Stmt], func: FunctionValue<'ctx>) {
        let cond_bb = self.context.append_basic_block(func, "while.cond");
        let body_bb = self.context.append_basic_block(func, "while.body");
        let exit_bb = self.context.append_basic_block(func, "while.exit");

        self.builder.build_unconditional_branch(cond_bb).unwrap();

        self.builder.position_at_end(cond_bb);
        let cond_val = self.emit_expr(condition).into_int_value();
        let cond_i1 = self
            .builder
            .build_int_compare(
                inkwell::IntPredicate::NE,
                cond_val,
                self.context.i64_type().const_int(0, false),
                "cond",
            )
            .unwrap();
        self.builder
            .build_conditional_branch(cond_i1, body_bb, exit_bb)
            .unwrap();

        self.builder.position_at_end(body_bb);
        for s in body {
            self.emit_stmt(s, func);
        }
        if self.needs_terminator() {
            self.builder.build_unconditional_branch(cond_bb).unwrap();
        }

        self.builder.position_at_end(exit_bb);
    }

    fn emit_expr(&mut self, expr: &Expr) -> BasicValueEnum<'ctx> {
        match expr {
            Expr::IntegerLiteral(n) => self.context.i64_type().const_int(*n as u64, true).into(),

            Expr::StringLiteral(s) => {
                let inner = s.trim_matches('"');
                self.builder
                    .build_global_string_ptr(inner, "str")
                    .unwrap()
                    .as_pointer_value()
                    .into()
            }

            Expr::Identifier(name) => {
                let ptr = *self.locals.get(name).expect("undefined variable");
                self.builder
                    .build_load(self.context.i64_type(), ptr, name)
                    .unwrap()
            }

            Expr::BinaryOp { op, lhs, rhs } => {
                let l = self.emit_expr(lhs).into_int_value();
                let r = self.emit_expr(rhs).into_int_value();
                match op {
                    BinOp::Add => self.builder.build_int_add(l, r, "add").unwrap().into(),
                    BinOp::Sub => self.builder.build_int_sub(l, r, "sub").unwrap().into(),
                    BinOp::Mul => self.builder.build_int_mul(l, r, "mul").unwrap().into(),
                    BinOp::Div => self
                        .builder
                        .build_int_signed_div(l, r, "div")
                        .unwrap()
                        .into(),
                    BinOp::EqEq => self.icmp(inkwell::IntPredicate::EQ, l, r, "eq"),
                    BinOp::NotEq => self.icmp(inkwell::IntPredicate::NE, l, r, "ne"),
                    BinOp::Less => self.icmp(inkwell::IntPredicate::SLT, l, r, "lt"),
                    BinOp::Greater => self.icmp(inkwell::IntPredicate::SGT, l, r, "gt"),
                    BinOp::LessEq => self.icmp(inkwell::IntPredicate::SLE, l, r, "le"),
                    BinOp::GreaterEq => self.icmp(inkwell::IntPredicate::SGE, l, r, "ge"),
                }
            }

            Expr::MethodCall {
                module,
                method,
                args,
            } if module == "io" => {
                assert_eq!(args.len(), 1, "io.{method} takes one argument");
                let arg = &args[0];
                let val = self.emit_expr(arg);
                let is_str = val.is_pointer_value();
                let fn_name = match (method.as_str(), is_str) {
                    ("print", true) => "btml_print",
                    ("print", false) => "btml_print_int",
                    ("println", true) => "btml_println",
                    ("println", false) => "btml_println_int",
                    (other, _) => panic!("unknown io method: {other}"),
                };
                let callee = self.module.get_function(fn_name).unwrap();
                self.builder.build_call(callee, &[val.into()], "").unwrap();
                self.context.i64_type().const_int(0, false).into()
            }

            Expr::MethodCall { module, method, .. } => panic!("unknown module: {module}.{method}"),

            Expr::Call { name, args } => {
                let callee = self
                    .module
                    .get_function(name)
                    .unwrap_or_else(|| panic!("unknown function: {name}"));
                let compiled_args: Vec<_> = args.iter().map(|a| self.emit_expr(a).into()).collect();
                match self
                    .builder
                    .build_call(callee, &compiled_args, "call")
                    .unwrap()
                    .try_as_basic_value()
                {
                    inkwell::values::ValueKind::Basic(v) if v.is_pointer_value() => v,
                    inkwell::values::ValueKind::Basic(v) => {
                        let i64_ty = self.context.i64_type();
                        let iv = v.into_int_value();
                        if iv.get_type() == i64_ty {
                            iv.into()
                        } else {
                            self.builder
                                .build_int_z_extend(iv, i64_ty, "call_ext")
                                .unwrap()
                                .into()
                        }
                    }
                    _ => self.context.i64_type().const_int(0, false).into(),
                }
            }

            Expr::NoArgCall { name } => {
                let callee = self
                    .module
                    .get_function(name)
                    .unwrap_or_else(|| panic!("unknown function: {name}"));
                match self
                    .builder
                    .build_call(callee, &[], "call")
                    .unwrap()
                    .try_as_basic_value()
                {
                    inkwell::values::ValueKind::Basic(v) if v.is_pointer_value() => v,
                    inkwell::values::ValueKind::Basic(v) => {
                        let i64_ty = self.context.i64_type();
                        let iv = v.into_int_value();
                        if iv.get_type() == i64_ty {
                            iv.into()
                        } else {
                            self.builder
                                .build_int_z_extend(iv, i64_ty, "call_ext")
                                .unwrap()
                                .into()
                        }
                    }
                    _ => self.context.i64_type().const_int(0, false).into(),
                }
            }
        }
    }

    fn build_alloca(&self, func: FunctionValue<'ctx>, name: &str) -> PointerValue<'ctx> {
        let entry = func.get_first_basic_block().unwrap();
        match entry.get_first_instruction() {
            Some(first) => self.builder.position_before(&first),
            None => self.builder.position_at_end(entry),
        }
        let alloca = self
            .builder
            .build_alloca(self.context.i64_type(), name)
            .unwrap();
        if let Some(bb) = self.builder.get_insert_block() {
            self.builder.position_at_end(bb);
        }
        alloca
    }

    fn icmp(
        &self,
        pred: inkwell::IntPredicate,
        l: inkwell::values::IntValue<'ctx>,
        r: inkwell::values::IntValue<'ctx>,
        name: &str,
    ) -> BasicValueEnum<'ctx> {
        let bit = self.builder.build_int_compare(pred, l, r, name).unwrap();
        self.builder
            .build_int_z_extend(bit, self.context.i64_type(), "zext")
            .unwrap()
            .into()
    }

    fn needs_terminator(&self) -> bool {
        self.builder
            .get_insert_block()
            .and_then(|b| b.get_terminator())
            .is_none()
    }
}
