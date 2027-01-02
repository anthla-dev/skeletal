use serde::Serialize;

pub const KB: u32 = 1024;
pub const MB: u32 = 1024 * KB;

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Limits {
    pub min_time_ms: u32,
    pub max_time_ms: u32,
    pub min_memory_mb: u32,
    pub max_memory_mb: u32,
    pub max_cases: u32,
    pub case_chars: u32,
    pub box_chars: u32,
    pub box_lines: u32,
    pub max_files: u32,
    pub file_chars: u32,
    pub total_file_chars: u32,
    pub name_chars: u32,
    pub download_name_chars: u32,
    pub problem_file_bytes: u32,
    pub template_chars: u32,
    pub command_chars: u32,
    pub output_bytes: u32,
    pub shown_stdout_chars: u32,
    pub shown_stderr_chars: u32,
    pub terminal_chars: u32,
    pub run_budget_ms: u32,
    pub check_pause_ms: u32,
    pub time_allowance: u32,
    pub grace_ms: u32,
    pub max_stack_mb: u32,
}

pub const LIMITS: Limits = Limits {
    min_time_ms: 100,
    max_time_ms: 10_000,
    min_memory_mb: 16,
    max_memory_mb: 1024,
    max_cases: 20,
    case_chars: 8 * MB,
    box_chars: 64 * KB,
    box_lines: 2000,
    max_files: 50,
    file_chars: 4 * MB,
    total_file_chars: 32 * MB,
    name_chars: 200,
    download_name_chars: 100,
    problem_file_bytes: 256 * MB,
    template_chars: 64 * KB,
    command_chars: 16 * KB,
    output_bytes: 64 * MB,
    shown_stdout_chars: 64 * KB,
    shown_stderr_chars: 16 * KB,
    terminal_chars: 2 * MB,
    run_budget_ms: 120_000,
    check_pause_ms: 500,
    time_allowance: 3,
    grace_ms: 500,
    max_stack_mb: 256,
};

pub const WAITS_MS: [u32; 5] = [500, 1000, 2000, 4000, 8000];

const _: () = {
    assert!(LIMITS.min_time_ms < LIMITS.max_time_ms);
    assert!(LIMITS.min_memory_mb < LIMITS.max_memory_mb);
    assert!(LIMITS.file_chars <= LIMITS.total_file_chars);
    assert!(LIMITS.shown_stdout_chars <= LIMITS.output_bytes);
    assert!((LIMITS.max_memory_mb + LIMITS.max_stack_mb) as u64 * MB as u64 <= 1 << 32);
};

pub fn stack_mb(memory_limit_mb: f64) -> f64 {
    memory_limit_mb.clamp(1.0, f64::from(LIMITS.max_stack_mb))
}

pub fn judged_time_ms(time_limit_ms: f64) -> f64 {
    (time_limit_ms * f64::from(LIMITS.time_allowance)).round()
}

pub fn kill_after_ms(time_limit_ms: f64) -> f64 {
    judged_time_ms(time_limit_ms) + f64::from(LIMITS.grace_ms)
}

pub fn max_memory_bytes(memory_limit_mb: f64) -> f64 {
    const WASM_MB: f64 = 4096.0;
    (memory_limit_mb + stack_mb(memory_limit_mb)).min(WASM_MB) * f64::from(MB)
}

pub fn program_memory_kb(memory_bytes: f64, memory_limit_mb: f64) -> f64 {
    ((memory_bytes / f64::from(KB)).floor() - stack_mb(memory_limit_mb) * 1024.0).max(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_gets_as_much_stack_as_memory_up_to_what_codeforces_gives() {
        assert_eq!([0.0, 1.0, 16.0, 100.0, 256.0, 1024.0].map(stack_mb), [1.0, 1.0, 16.0, 100.0, 256.0, 256.0]);
    }

    #[test]
    fn the_stack_is_left_out_of_the_memory_a_program_is_said_to_use() {
        let mb = f64::from(MB);
        assert_eq!(program_memory_kb(128.0 * mb, 64.0), 64.0 * 1024.0);
        assert_eq!(program_memory_kb(68.0 * mb + 1536.0, 64.0), 4.0 * 1024.0 + 1.0);
        assert_eq!(program_memory_kb(mb, 64.0), 0.0);
    }

    #[test]
    fn webassembly_gets_three_times_the_time_and_is_stopped_half_a_second_after_it() {
        assert_eq!([1000.0, 1234.4].map(judged_time_ms), [3000.0, 3703.0]);
        assert_eq!(kill_after_ms(1000.0), 3500.0);
    }

    #[test]
    fn the_stack_comes_on_top_of_the_memory_limit_within_4_gb() {
        let mb = f64::from(MB);
        assert_eq!([1024.0, 64.0, 4090.0].map(max_memory_bytes), [1280.0 * mb, 128.0 * mb, 4096.0 * mb]);
    }
}
