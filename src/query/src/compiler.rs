// Copyright (C) 2026 Revetment
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

use super::*;

pub fn compile_query(query: &str, now: DateTime<Utc>, default_tz: Tz) -> Result<CompiledQuery> {
    let ast = parse_query(query)?;
    let mut params = Vec::new();
    let mut uses_fts = false;
    let where_sql = compile_expr(&ast, now, default_tz, &mut params, &mut uses_fts)?;
    Ok(CompiledQuery {
        where_sql,
        params,
        uses_fts,
    })
}

fn compile_expr(
    expr: &Expr,
    now: DateTime<Utc>,
    tz: Tz,
    params: &mut Vec<SqlParam>,
    uses_fts: &mut bool,
) -> Result<String> {
    match expr {
        Expr::MatchAll => Ok("1 = 1".to_string()),
        Expr::And(a, b) => {
            let lhs = compile_expr(a, now, tz, params, uses_fts)?;
            let rhs = compile_expr(b, now, tz, params, uses_fts)?;
            Ok(format!("({lhs} AND {rhs})"))
        }
        Expr::Or(a, b) => {
            let lhs = compile_expr(a, now, tz, params, uses_fts)?;
            let rhs = compile_expr(b, now, tz, params, uses_fts)?;
            Ok(format!("({lhs} OR {rhs})"))
        }
        Expr::Not(inner) => {
            let sub = compile_expr(inner, now, tz, params, uses_fts)?;
            Ok(format!("(NOT {sub})"))
        }
        Expr::Exists(field) => {
            if let Some(json_key) = field.strip_prefix("fields.") {
                params.push(SqlParam::Text(format!("$.{json_key}")));
                Ok("json_extract(e.fields_json, ?) IS NOT NULL".to_string())
            } else {
                let col = sql_column_for_field(field);
                Ok(format!("{col} IS NOT NULL"))
            }
        }
        Expr::FieldOp {
            field,
            op,
            value,
            position,
        } => compile_field_op(field, *op, value, *position, now, tz, params),
        Expr::FieldRange {
            field,
            low,
            high,
            position,
        } => compile_field_range(field, low, high, *position, now, tz, params),
        Expr::FreeText(term) => {
            *uses_fts = true;
            let fts_phrase = sanitize_fts5_phrase(term);
            params.push(SqlParam::Text(fts_phrase));
            Ok("e.id IN (SELECT rowid FROM events_fts WHERE events_fts MATCH ?)".to_string())
        }
    }
}

fn severity_rank_sql() -> &'static str {
    "(CASE e.severity WHEN 'critical' THEN 4 WHEN 'high' THEN 3 \
     WHEN 'medium' THEN 2 WHEN 'low' THEN 1 ELSE 0 END)"
}

fn severity_rank(value: &str, pos: usize) -> Result<i64> {
    wakeline_core::Severity::parse(value)
        .map(|severity| severity.rank())
        .ok_or_else(|| WakelineError::QuerySyntax {
            position: pos,
            reason: format!("unknown severity '{value}'"),
            fix: "Use informational, low, medium, high or critical.".to_string(),
        })
}

fn sql_column_for_field(field: &str) -> &'static str {
    match field {
        "ts" => "e.event_ts_epoch",
        "host" => "e.host",
        "user" => "e.user",
        "src_ip" => "e.src_ip",
        "dst_ip" => "e.dst_ip",
        "src_port" => "e.src_port",
        "dst_port" => "e.dst_port",
        "action" => "e.action",
        "outcome" => "e.outcome",
        "process" => "e.process",
        "severity" => "e.severity",
        "message" => "e.message",
        "source_id" => "e.source_id",
        "redacted" => "e.redacted",
        "demo" => "e.is_demo",
        _ => "e.message",
    }
}

fn compile_field_op(
    field: &str,
    op: CompareOp,
    value: &str,
    pos: usize,
    now: DateTime<Utc>,
    tz: Tz,
    params: &mut Vec<SqlParam>,
) -> Result<String> {
    let sql_op = match op {
        CompareOp::Eq => "=",
        CompareOp::Gt => ">",
        CompareOp::Ge => ">=",
        CompareOp::Lt => "<",
        CompareOp::Le => "<=",
    };

    if field == "ts" {
        let dt = parse_time_expr(value, now, tz, pos)?;
        params.push(SqlParam::Int(dt.timestamp()));
        return Ok(format!("e.event_ts_epoch {sql_op} ?"));
    }

    if matches!(field, "src_port" | "dst_port" | "source_id") {
        let num = value
            .parse::<i64>()
            .map_err(|_| WakelineError::QuerySyntax {
                position: pos,
                reason: format!("field '{field}' requires an integer, got '{value}'"),
                fix: "Provide a numeric port or identifier.".to_string(),
            })?;
        params.push(SqlParam::Int(num));
        let col = sql_column_for_field(field);
        return Ok(format!("{col} {sql_op} ?"));
    }

    if matches!(field, "redacted" | "demo") {
        let flag = match value.to_ascii_lowercase().as_str() {
            "true" | "1" | "yes" => 1,
            "false" | "0" | "no" => 0,
            _ => {
                return Err(WakelineError::QuerySyntax {
                    position: pos,
                    reason: format!("field '{field}' expects true or false"),
                    fix: "Use redacted:true or redacted:false.".to_string(),
                })
            }
        };
        params.push(SqlParam::Int(flag));
        let col = sql_column_for_field(field);
        return Ok(format!("{col} = ?"));
    }

    if matches!(field, "src_ip" | "dst_ip") && op == CompareOp::Eq && value.contains('/') {
        let net: IpNet = value.parse().map_err(|_| WakelineError::QuerySyntax {
            position: pos,
            reason: format!("invalid CIDR network '{value}'"),
            fix: "Specify a valid IPv4 or IPv6 CIDR such as 10.0.0.0/8.".to_string(),
        })?;
        params.push(SqlParam::Text(net.to_string()));
        let col = sql_column_for_field(field);
        return Ok(format!("ip_in_cidr({col}, ?) = 1"));
    }

    if let Some(json_key) = field.strip_prefix("fields.") {
        params.push(SqlParam::Text(format!("$.{json_key}")));
        if op == CompareOp::Eq && value.contains('*') {
            params.push(SqlParam::Text(wildcard_to_like(value)));
            return Ok(
                "CAST(json_extract(e.fields_json, ?) AS TEXT) LIKE ? ESCAPE '\\'".to_string(),
            );
        }
        if let Ok(num) = value.parse::<i64>() {
            params.push(SqlParam::Int(num));
            return Ok(format!(
                "CAST(json_extract(e.fields_json, ?) AS REAL) {sql_op} ?"
            ));
        }
        params.push(SqlParam::Text(value.to_string()));
        return Ok(format!(
            "CAST(json_extract(e.fields_json, ?) AS TEXT) {sql_op} ?"
        ));
    }

    let col = sql_column_for_field(field);
    if op == CompareOp::Eq && value.contains('*') {
        params.push(SqlParam::Text(wildcard_to_like(value)));
        return Ok(format!("{col} LIKE ? ESCAPE '\\'"));
    }

    if field == "severity" {
        params.push(SqlParam::Int(severity_rank(value, pos)?));
        return Ok(format!("{} {sql_op} ?", severity_rank_sql()));
    }
    params.push(SqlParam::Text(value.to_string()));
    Ok(format!("{col} {sql_op} ?"))
}

fn compile_field_range(
    field: &str,
    low: &str,
    high: &str,
    pos: usize,
    now: DateTime<Utc>,
    tz: Tz,
    params: &mut Vec<SqlParam>,
) -> Result<String> {
    if field == "ts" {
        let lo = parse_time_expr(low, now, tz, pos)?.timestamp();
        let hi = parse_time_expr(high, now, tz, pos)?.timestamp();
        params.push(SqlParam::Int(lo));
        params.push(SqlParam::Int(hi));
        return Ok("(e.event_ts_epoch >= ? AND e.event_ts_epoch <= ?)".to_string());
    }
    if matches!(field, "src_port" | "dst_port" | "source_id") {
        let lo = low.parse::<i64>().map_err(|_| WakelineError::QuerySyntax {
            position: pos,
            reason: format!("invalid lower bound '{low}' for '{field}'"),
            fix: "Use integer bounds for numeric ranges.".to_string(),
        })?;
        let hi = high
            .parse::<i64>()
            .map_err(|_| WakelineError::QuerySyntax {
                position: pos,
                reason: format!("invalid upper bound '{high}' for '{field}'"),
                fix: "Use integer bounds for numeric ranges.".to_string(),
            })?;
        let col = sql_column_for_field(field);
        params.push(SqlParam::Int(lo));
        params.push(SqlParam::Int(hi));
        return Ok(format!("({col} >= ? AND {col} <= ?)"));
    }
    if field == "severity" {
        params.push(SqlParam::Int(severity_rank(low, pos)?));
        params.push(SqlParam::Int(severity_rank(high, pos)?));
        let rank_sql = severity_rank_sql();
        return Ok(format!("({rank_sql} >= ? AND {rank_sql} <= ?)"));
    }
    if let Some(json_key) = field.strip_prefix("fields.") {
        let path = format!("$.{json_key}");
        if let (Ok(lo), Ok(hi)) = (low.parse::<i64>(), high.parse::<i64>()) {
            params.push(SqlParam::Text(path.clone()));
            params.push(SqlParam::Int(lo));
            params.push(SqlParam::Text(path));
            params.push(SqlParam::Int(hi));
            return Ok(
                "(CAST(json_extract(e.fields_json, ?) AS REAL) >= ? AND \
                 CAST(json_extract(e.fields_json, ?) AS REAL) <= ?)"
                    .to_string(),
            );
        }
        params.push(SqlParam::Text(path.clone()));
        params.push(SqlParam::Text(low.to_string()));
        params.push(SqlParam::Text(path));
        params.push(SqlParam::Text(high.to_string()));
        return Ok(
            "(CAST(json_extract(e.fields_json, ?) AS TEXT) >= ? AND \
             CAST(json_extract(e.fields_json, ?) AS TEXT) <= ?)"
                .to_string(),
        );
    }
    let col = sql_column_for_field(field);
    params.push(SqlParam::Text(low.to_string()));
    params.push(SqlParam::Text(high.to_string()));
    Ok(format!("({col} >= ? AND {col} <= ?)"))
}

fn wildcard_to_like(pattern: &str) -> String {
    let mut out = String::with_capacity(pattern.len() + 4);
    for ch in pattern.chars() {
        match ch {
            '*' => out.push('%'),
            '%' => out.push_str("\\%"),
            '_' => out.push_str("\\_"),
            '\\' => out.push_str("\\\\"),
            other => out.push(other),
        }
    }
    out
}

fn sanitize_fts5_phrase(term: &str) -> String {
    if let Some(prefix) = term.strip_suffix('*') {
        if !prefix.is_empty() && prefix.chars().all(|c| c.is_alphanumeric() || c == '_') {
            return format!("\"{prefix}\"*");
        }
    }
    let escaped = term.replace('"', "\"\"");
    format!("\"{escaped}\"")
}
