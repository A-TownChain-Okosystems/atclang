// Copyright (c) 2026 Michael Wroblewski — Apache-2.0
//! AST -> Bytecode-Lowering (Welle 2, Fortschreibung SCR-0128 Stufe 1:
//! if/else, while, Vergleiche mit PC-relativen Spruengen, i16-Distanzen).
//! Fail-closed: jede nicht im Subset unterstuetzte Form ist ein Lowering-Fehler,
//! jede erzeugte Funktion wird vor Rueckgabe gegen den Bytecode-Verifizierer
//! geprueft (verify vor trust).
//!
//! Ablaufmodell: Programmstatements ausser Funktionsdefinitionen bilden die
//! implizite Einstiegsfunktion `__main__` (Index 0, lokale Variablen sind die
//! top-level lets). Gibt es keine top-level Statements und genau eine
//! nutzerdefinierte Funktion `main`, ist diese der Entry.

use crate::ast::{Expr, FunctionDef, Program, Stmt};
use crate::bytecode::{Bytecode, Instruction};
use std::collections::HashMap;

/// Ein vom Lowering abgelehnter Zustand (fail-closed).
#[derive(Debug, Clone, PartialEq)]
pub struct LowerError {
    pub message: String,
}

impl LowerError {
    fn new(msg: impl Into<String>) -> Self {
        Self {
            message: msg.into(),
        }
    }
}

/// Funktionsindex -> Name, Parametzahl, verifizierter Bytecode.
#[derive(Debug, Clone, PartialEq)]
pub struct CompiledFunction {
    pub name: String,
    pub param_count: u16,
    pub local_count: u16,
    pub bytecode: Bytecode,
}

/// Vollstaendig verifiziertes Kompilat eines Programms.
#[derive(Debug, Clone, PartialEq)]
pub struct CompiledProgram {
    pub functions: Vec<CompiledFunction>,
    /// Einstiegsfunktion (Index), deren Rueckgabewert `execute` liefert.
    pub entry: u16,
}

impl CompiledProgram {
    pub fn function_count(&self) -> u16 {
        self.functions.len() as u16
    }

    /// Re-validates the complete compiled program before execution/trust.
    pub fn verify(&self) -> Result<(), LowerError> {
        if self.functions.is_empty() {
            return Err(LowerError::new("Programm enthaelt keine Funktionen"));
        }
        if self.entry as usize >= self.functions.len() {
            return Err(LowerError::new("ungueltige Entry-Funktion"));
        }
        if self.functions.len() > u16::MAX as usize {
            return Err(LowerError::new("zu viele Funktionen"));
        }
        let signatures: Vec<u16> = self.functions.iter().map(|f| f.param_count).collect();
        for f in &self.functions {
            if f.param_count > f.local_count {
                return Err(LowerError::new(format!(
                    "Funktion {} hat mehr Parameter als lokale Slots",
                    f.name
                )));
            }
            f.bytecode
                .verify_with_signatures(f.local_count, &signatures)
                .map_err(|e| {
                    LowerError::new(format!("Verifizierer lehnte Funktion {} ab: {e:?}", f.name))
                })?;
        }
        Ok(())
    }
}

const ENTRY: &str = "__main__";

struct FnLowerer<'a> {
    /// name -> (Funktionsindex, Parametzahl)
    fn_ids: &'a HashMap<String, (u16, u16)>,
    function_name: &'a str,
    locals: HashMap<String, u16>,
    next_local: u16,
    out: Vec<Instruction>,
}

impl<'a> FnLowerer<'a> {
    fn local_slot(&mut self, name: &str) -> Result<u16, LowerError> {
        if let Some(i) = self.locals.get(name) {
            return Ok(*i);
        }
        if self.next_local == u16::MAX {
            return Err(LowerError::new(format!(
                "Lokal-Limit ueberschritten in Funktion {}",
                self.function_name
            )));
        }
        let i = self.next_local;
        self.next_local += 1;
        self.locals.insert(name.to_string(), i);
        Ok(i)
    }

    /// PC-relative Sprungdistanz (Basis: Folgeinstruktion), i16-bereichsgeprueft.
    fn disp(&self, from: usize, to: usize) -> Result<i16, LowerError> {
        let d = to as i64 - (from as i64 + 1);
        if d < i16::MIN as i64 || d > i16::MAX as i64 {
            return Err(LowerError::new(
                "Sprungdistanz ueberschreitet i16-Bereich (Funktion zu gross)",
            ));
        }
        Ok(d as i16)
    }

    fn lower_stmt(&mut self, s: &Stmt, top_level: bool) -> Result<(), LowerError> {
        match s {
            Stmt::Let(l) => {
                let Some(value) = &l.value else {
                    return Err(LowerError::new(format!(
                        "let ohne Initialisierung wird nicht unterstuetzt ({} in {})",
                        l.name, self.function_name
                    )));
                };
                let slot = self.local_slot(&l.name)?;
                self.lower_expr(value)?;
                self.out.push(Instruction::StoreLocal(slot));
                Ok(())
            }
            Stmt::Return { value } => {
                if top_level {
                    return Err(LowerError::new(
                        "return ist nur innerhalb von Funktionen erlaubt",
                    ));
                }
                match value {
                    Some(v) => self.lower_expr(v)?,
                    None => self.out.push(Instruction::ConstI64(0)),
                }
                self.out.push(Instruction::Return);
                Ok(())
            }
            Stmt::Expr(e) => {
                self.lower_expr(e)?;
                self.out.push(Instruction::Pop);
                Ok(())
            }
            Stmt::If {
                cond,
                then_body,
                else_body,
            } => {
                self.lower_expr(cond)?;
                let jif = self.out.len();
                self.out.push(Instruction::JumpIfFalse(0));
                for s in then_body {
                    self.lower_stmt(s, top_level)?;
                }
                match else_body {
                    Some(eb) => {
                        let jend = self.out.len();
                        self.out.push(Instruction::Jump(0));
                        let d = self.disp(jif, self.out.len())?;
                        self.out[jif] = Instruction::JumpIfFalse(d);
                        for s in eb {
                            self.lower_stmt(s, top_level)?;
                        }
                        let d2 = self.disp(jend, self.out.len())?;
                        self.out[jend] = Instruction::Jump(d2);
                    }
                    None => {
                        let d = self.disp(jif, self.out.len())?;
                        self.out[jif] = Instruction::JumpIfFalse(d);
                    }
                }
                Ok(())
            }
            Stmt::While { cond, body } => {
                let start = self.out.len();
                self.lower_expr(cond)?;
                let jif = self.out.len();
                self.out.push(Instruction::JumpIfFalse(0));
                for s in body {
                    self.lower_stmt(s, top_level)?;
                }
                // Ruecksprung zum Schleifenkopf (i16, negativ).
                let d_back = self.disp(self.out.len(), start)?;
                self.out.push(Instruction::Jump(d_back));
                let d_fwd = self.disp(jif, self.out.len())?;
                self.out[jif] = Instruction::JumpIfFalse(d_fwd);
                Ok(())
            }
            Stmt::Fn(_) | Stmt::NativeFunction { .. } => Err(LowerError::new(format!(
                "Funktionsdefinition ist nur auf Programmebene erlaubt (in {})",
                self.function_name
            ))),
            Stmt::Contract { .. } => Err(LowerError::new(format!(
                "Vertragsdeklaration ist auf Funktionsebene nicht ausfuehrbar (in {})",
                self.function_name
            ))),
            Stmt::Use { .. } | Stmt::Struct { .. } | Stmt::Enum { .. } => Err(LowerError::new(
                "Native Deklaration ist nur Metadatum und kann nicht als Statement ausgefuehrt werden",
            )),
        }
    }

    fn lower_expr(&mut self, e: &Expr) -> Result<(), LowerError> {
        match e {
            Expr::Int(v) => self.out.push(Instruction::ConstI64(*v)),
            Expr::BigInt(_) => {
                return Err(LowerError::new(
                    "Integerliteral liegt ausserhalb des aktuellen i64-VM-Ausfuehrungsbereichs",
                ))
            }
            Expr::String(_) => {
                return Err(LowerError::new(
                    "Stringliteral wird vom aktuellen i64-VM-Ausfuehrungsprofil nicht ausgefuehrt",
                ))
            }
            Expr::Ident(name) => match self.locals.get(name) {
                Some(i) => self.out.push(Instruction::LoadLocal(*i)),
                None => {
                    return Err(LowerError::new(format!(
                        "unbekannter Bezeichner '{}' in Funktion {}",
                        name, self.function_name
                    )))
                }
            },
            Expr::Unary { op, operand } => match op.as_str() {
                "-" => {
                    self.out.push(Instruction::ConstI64(0));
                    self.lower_expr(operand)?;
                    self.out.push(Instruction::Sub);
                }
                "+" => self.lower_expr(operand)?,
                other => {
                    return Err(LowerError::new(format!(
                        "unarer Operator '{other}' ist nicht im Subset"
                    )))
                }
            },
            Expr::Binary { op, left, right } => {
                self.lower_expr(left)?;
                self.lower_expr(right)?;
                match op.as_str() {
                    "+" => self.out.push(Instruction::Add),
                    "-" => self.out.push(Instruction::Sub),
                    "*" => self.out.push(Instruction::Mul),
                    "/" => self.out.push(Instruction::Div),
                    "==" => self.out.push(Instruction::Eq),
                    "!=" => self.out.push(Instruction::Ne),
                    "<" => self.out.push(Instruction::Lt),
                    ">" => self.out.push(Instruction::Gt),
                    "<=" => self.out.push(Instruction::Le),
                    ">=" => self.out.push(Instruction::Ge),
                    other => {
                        return Err(LowerError::new(format!(
                            "Operator '{other}' ist nicht im Subset"
                        )))
                    }
                }
            }
            Expr::Call { target, args } => {
                let Expr::Ident(fname) = target.as_ref() else {
                    return Err(LowerError::new(
                        "Aufrufziel muss ein Bezeichner sein (keine First-Class-Funktionen)",
                    ));
                };
                if args.len() > u16::MAX as usize {
                    return Err(LowerError::new("Argumentanzahl ueberschritten"));
                }
                let Some((fid, param_count)) = self.fn_ids.get(fname.as_str()) else {
                    return Err(LowerError::new(format!(
                        "Aufruf unbekannter Funktion '{fname}'"
                    )));
                };
                if *param_count != args.len() as u16 {
                    return Err(LowerError::new(format!(
                        "Argumentzahl passt nicht: '{fname}' erwartet {}, Aufruf mit {}",
                        param_count,
                        args.len()
                    )));
                }
                for a in args {
                    self.lower_expr(a)?;
                }
                self.out.push(Instruction::Call {
                    function: *fid,
                    argc: args.len() as u16,
                });
            }
            Expr::IndexAccess { .. } => {
                return Err(LowerError::new(
                    "Indexzugriff ist geparst, aber im aktuellen VM-Profil noch nicht lowerbar",
                ));
            }
        }
        Ok(())
    }
}

fn finish_function(
    l: FnLowerer,
    name: String,
    param_count: u16,
) -> Result<CompiledFunction, LowerError> {
    let mut instructions = l.out;
    let last_is_return = matches!(instructions.last(), Some(Instruction::Return));
    if !last_is_return {
        instructions.push(Instruction::ConstI64(0));
        instructions.push(Instruction::Return);
    }
    let bytecode = Bytecode { instructions };
    let local_count = l.next_local;
    if param_count > local_count {
        return Err(LowerError::new(format!(
            "Parameterzahl ueberschreitet lokale Slots in Funktion {name}"
        )));
    }
    let function_count = l.fn_ids.len() as u16;
    bytecode
        .verify(local_count, function_count)
        .map_err(|e| LowerError::new(format!("Verifizierer lehnte Funktion {name} ab: {e:?}")))?;
    Ok(CompiledFunction {
        name,
        param_count,
        local_count,
        bytecode,
    })
}

/// Lowered eine nutzerdefinierte Funktion (nicht der Entry).
fn lower_user_function(
    f: &FunctionDef,
    fn_ids: &HashMap<String, (u16, u16)>,
) -> Result<CompiledFunction, LowerError> {
    if f.params.len() > u16::MAX as usize {
        return Err(LowerError::new(format!(
            "Parameterzahl ueberschritten in Funktion {}",
            f.name
        )));
    }
    let mut lowerer = FnLowerer {
        fn_ids,
        function_name: &f.name,
        locals: HashMap::new(),
        next_local: 0,
        out: Vec::new(),
    };
    for p in &f.params {
        // Slot nur registrieren — die VM liefert die Argumente als lokale Werte.
        lowerer.local_slot(&p.name)?;
    }
    for s in &f.body {
        lowerer.lower_stmt(s, false)?;
    }
    finish_function(lowerer, f.name.clone(), f.params.len() as u16)
}

/// Erster Vertrag der Deklarationsliste, sofern vorhanden.
///
/// Vertraege sind auf Programmebene erlaubt; alles andere waere bereits im
/// Parser ein Fehler. Der Rumpf liegt heute nur als ausgeglichener Tokenstrom
/// vor (keine Semantik, kein IR) — genau deshalb muss das Lowering ihn
/// ablehnen statt ihn zu verwerfen.
fn find_contract(stmts: &[Stmt]) -> Option<(&str, &[String], &[String])> {
    for s in stmts {
        if let Stmt::Contract {
            name,
            bases,
            body_tokens,
        } = s
        {
            return Some((name.as_str(), bases.as_slice(), body_tokens.as_slice()));
        }
    }
    None
}

/// Zaehlt die im Tokenstrom sichtbaren Bestandteile eines Vertragsrumpfs:
/// (Funktionen, Zustandsfelder, Events, require-Guards).
///
/// Die Zaehlung ist eine ehrliche Untergrenze des Verlusts: sie benennt, was ein
/// Ersatzprogramm verschluckt haette. Sie ist keine Semantikpruefung.
fn contract_surface(body_tokens: &[String]) -> (usize, usize, usize, usize) {
    let mut fns = 0usize;
    let mut states = 0usize;
    let mut events = 0usize;
    let mut guards = 0usize;
    for t in body_tokens {
        match t.as_str() {
            "fn" | "function" => fns += 1,
            "state" => states += 1,
            "event" => events += 1,
            "require" => guards += 1,
            _ => {}
        }
    }
    (fns, states, events, guards)
}

/// E1 (Audit 12.11.2026, F1) — fail-closed Gate fuer Quellen, deren deklarierte
/// Logik nicht zu Bytecode gesenkt wird.
///
/// Vertragsruempfe werden heute nicht gesenkt. Sie duerfen deshalb nicht
/// uebersprungen werden: ein Vertrag, dessen Logik verworfen wird, ist kein
/// ausfuehrbares Programm. Die Ablehnung steht vor jedem Aufbau, damit kein
/// Ersatzprogramm (`ConstI64(0); Return`) und kein falsches Exit-Code-0
/// entstehen kann. Compiler-Erfolg ist kein ausfuehrbarer Vertrag.
///
/// Dasselbe Gate nutzen `atc check` und `atc run`, damit Pruefung und
/// Ausfuehrung fuer diesen Befund nicht auseinanderlaufen.
pub fn executable_subset_gate(prog: &Program) -> Result<(), LowerError> {
    let Some((name, bases, body_tokens)) = find_contract(&prog.statements) else {
        return Ok(());
    };
    let (fns, states, events, guards) = contract_surface(body_tokens);
    let basis = if bases.is_empty() {
        "ohne Basis".to_string()
    } else {
        format!("Basen: {}", bases.join(", "))
    };
    Err(LowerError::new(format!(
        "Vertrag '{name}' ({basis}) ist nicht ausfuehrbar: ATCLang senkt Vertragsruempfe nicht \
         zu Bytecode ({fns} Funktionen, {states} Zustandsfelder, {events} Events, {guards} \
         require-Guards, {} Tokens im Rumpf). Der Vertrag wird abgelehnt, statt ihn mit einem \
         Ersatzprogramm anzunehmen",
        body_tokens.len()
    )))
}

/// Ein Programm ohne Einstiegspunkt ist nicht ausfuehrbar: es gibt weder
/// Top-Level-Code noch eine Funktion `main`.
///
/// Das Lowering selbst bleibt fuer Deklarationsmodule nutzbar (Werkzeuge,
/// spaetere Verknuepfung); `run` und ein Deployment duerfen daraus aber keinen
/// Erfolg machen. Frueher ergab diese Lage eine leere `__main__` mit
/// `ConstI64(0); Return` — also Ausgabe 0 und Exit 0 fuer "nichts".
pub fn require_entry_point(prog: &Program) -> Result<(), LowerError> {
    let has_top_level = prog.statements.iter().any(|s| {
        matches!(
            s,
            Stmt::Let(_)
                | Stmt::Return { .. }
                | Stmt::Expr(_)
                | Stmt::If { .. }
                | Stmt::While { .. }
        )
    });
    let has_main = prog
        .statements
        .iter()
        .any(|s| matches!(s, Stmt::Fn(f) if f.name == "main"));
    if has_top_level || has_main {
        return Ok(());
    }
    Err(LowerError::new(
        "Programm enthaelt keinen ausfuehrbaren Einstiegspunkt: weder Top-Level-Code noch eine \
         Funktion `main`. Eine leere __main__ wird nicht als Programm ausgefuehrt",
    ))
}

/// Lowered ein komplettes Programm: Entry + alle Funktionen, alles verifiziert.
pub fn lower_program(prog: &Program) -> Result<CompiledProgram, LowerError> {
    // E1 fail-closed vor jedem Aufbau (siehe `executable_subset_gate`).
    executable_subset_gate(prog)?;
    // Funktionsindex-Tabelle: Index 0 reserviert fuer __main__.
    let mut fn_ids: HashMap<String, (u16, u16)> = HashMap::new();
    fn_ids.insert(ENTRY.to_string(), (0, 0));
    for s in &prog.statements {
        if let Stmt::Fn(f) = s {
            if fn_ids.len() >= u16::MAX as usize {
                return Err(LowerError::new(
                    "Funktionsanzahl ueberschreitet kanonisches Limit",
                ));
            }
            if f.params.len() >= u16::MAX as usize {
                return Err(LowerError::new(format!(
                    "Parameterzahl ueberschreitet kanonisches Limit in Funktion {}",
                    f.name
                )));
            }
            let idx = fn_ids.len() as u16;
            if fn_ids
                .insert(f.name.clone(), (idx, f.params.len() as u16))
                .is_some()
            {
                return Err(LowerError::new(format!(
                    "doppelte Funktionsdefinition '{}'",
                    f.name
                )));
            }
        }
    }
    // Entry senken: alle Nicht-Fn-Statements in __main__.
    let mut main_lowerer = FnLowerer {
        fn_ids: &fn_ids,
        function_name: ENTRY,
        locals: HashMap::new(),
        next_local: 0,
        out: Vec::new(),
    };
    let mut main_has_code = false;
    for s in &prog.statements {
        if matches!(
            s,
            Stmt::Fn(_)
                | Stmt::NativeFunction { .. }
                | Stmt::Use { .. }
                | Stmt::Struct { .. }
                | Stmt::Enum { .. }
                | Stmt::Contract { .. } // oben fail-closed abgelehnt, hier nie erreicht
        ) {
            continue;
        }
        main_has_code = true;
        main_lowerer.lower_stmt(s, true)?;
    }
    let entry_fn = finish_function(main_lowerer, ENTRY.to_string(), 0)?;

    // Entry-Auswahl: fn main nur nutzen, wenn __main__ leer ist. Ob ueberhaupt
    // ein Einstiegspunkt existiert, prueft `require_entry_point` an der
    // Ausfuehrungs-/Deployment-Grenze — nicht das Lowering.
    let entry = if main_has_code {
        0
    } else {
        fn_ids.get("main").map_or(0, |(idx, _)| *idx)
    };

    let mut functions = vec![entry_fn];
    for s in &prog.statements {
        if let Stmt::Fn(f) = s {
            functions.push(lower_user_function(f, &fn_ids)?);
        }
    }
    let compiled = CompiledProgram { functions, entry };
    compiled.verify()?;
    Ok(compiled)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(src: &str) -> i64 {
        let prog = crate::parser::parse_program(src).expect("Parse-Fehler");
        let compiled = lower_program(&prog).expect("Lowering-Fehler");
        crate::vm::execute(&compiled).expect("Run-Fehler")
    }

    #[test]
    fn index_access_lowering_fails_closed_until_vm_semantics_exist() {
        let prog = crate::parser::parse_program("let value = items[0];")
            .expect("IndexAccess syntax should parse");
        let err = lower_program(&prog).expect_err("IndexAccess must not silently lower");
        assert!(
            err.message.contains("Indexzugriff ist geparst"),
            "unexpected lowering error: {:?}", err
        );
    }

    #[test]
    fn compiled_program_symbol_surface() {
        // Bound catalog symbols exercised here: CompiledProgram::function_count
        // und CompiledProgram::verify.
        let prog =
            crate::parser::parse_program("fn main() -> i64 { return 1; }").expect("Parse-Fehler");
        let compiled = lower_program(&prog).expect("Lowering-Fehler");
        assert!(compiled.function_count() >= 1);
        assert!(compiled.verify().is_ok());
        // Leeres Programm und ungueltige Entry-Funktion schlagen fehl
        let empty = CompiledProgram {
            functions: vec![],
            entry: 0,
        };
        assert!(empty.verify().is_err());
    }

    #[test]
    fn if_ohne_else_waehlt_zweig() {
        // fn m(a) { if a < 0 { return 0 - a; } return a; } — keine main-Nutzerfn,
        // Entry = __main__ leer -> main nutzen
        assert_eq!(
            run(
                "fn abs(x: i64) -> i64 { if x < 0 { return 0 - x; } return x; }
                 fn main() -> i64 { return abs(0 - 5); }"
            ),
            5
        );
        assert_eq!(
            run(
                "fn abs(x: i64) -> i64 { if x < 0 { return 0 - x; } return x; }
                 fn main() -> i64 { return abs(7); }"
            ),
            7
        );
    }

    #[test]
    fn if_else_beide_zweige() {
        assert_eq!(
            run(
                "fn max(a: i64, b: i64) -> i64 { if a < b { return b; } else { return a; } }
                 fn main() -> i64 { return max(3, 9) + max(9, 3); }"
            ),
            18
        );
    }

    #[test]
    fn while_fakultaet() {
        assert_eq!(
            run("fn fact(n: i64) -> i64 { let r = 1; let i = 2; while i < n + 1 { let r = r * i; let i = i + 1; } return r; }
                 fn main() -> i64 { return fact(5); }"),
            120
        );
    }

    #[test]
    fn while_nulldurchlauf() {
        assert_eq!(
            run(
                "fn f(n: i64) -> i64 { while n < 0 { let n = n + 1; } return n; }
                 fn main() -> i64 { return f(42); }"
            ),
            42
        );
    }

    #[test]
    fn vergleichsoperatoren_ende_zu_ende() {
        let src = "fn cmp(a: i64, b: i64) -> i64 { return a < b; }
                   fn main() -> i64 { return cmp(1, 2) + 10 * cmp(2, 1) + 100 * (1 == 1) + 1000 * (1 != 1); }";
        // 1 + 0 + 100 + 0
        assert_eq!(run(src), 101);
    }

    #[test]
    fn else_if_kette() {
        assert_eq!(
            run("fn sign(x: i64) -> i64 { if x < 0 { return 0 - 1; } else if 0 < x { return 1; } return 0; }
                 fn main() -> i64 { return sign(0 - 3) + 2 * sign(0) + 3 * sign(9); }"),
            2
        );
    }

    #[test]
    fn while_laenge_begrenzt_nicht_endlos() {
        // Endlosschleife-Schutz ist Laufzeit-Ende nicht — aber deterministisch:
        // hier nur Korrektheit des Ruecksprungs ueber 3 Iterationen.
        assert_eq!(
            run(
                "fn f() -> i64 { let i = 0; while i < 3 { let i = i + 1; } return i; }
                 fn main() -> i64 { return f(); }"
            ),
            3
        );
    }

    #[test]
    fn unbekannter_operator_nach_wie_vor_fail_closed() {
        let prog = crate::parser::parse_program("fn main() -> i64 { return 1 && 2; }");
        assert!(prog.is_err()); // '&&' lexikographisch nicht im Subset
    }
}
