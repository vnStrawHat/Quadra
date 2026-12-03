//! The colours of the dashboard, `0xrrggbb`.
//!
//! From gui-bench (github.com/zortax/gui-bench, `apps/shared/dashboard.rs` at commit `09e4a1f`,
//! Apache-2.0), the spec every app of that benchmark draws from. Changed here: the one file
//! is split in four to keep to this repository's file size and formatted as its files are, and its
//! tests are left out.

#![allow(dead_code)]

pub const PAGE_BG: u32 = 0xf3f4f6;
pub const CARD_BG: u32 = 0xffffff;
pub const TEXT: u32 = 0x111827;
pub const MUTED: u32 = 0x6b7280;
pub const RULE: u32 = 0xe5e7eb;
pub const SHADOW: u32 = 0x111827;

pub const SIDEBAR_BG: u32 = 0x111827;
pub const SIDEBAR_TEXT: u32 = 0xd1d5db;
pub const SIDEBAR_MUTED: u32 = 0x9ca3af;
pub const SIDEBAR_RULE: u32 = 0x1f2937;
pub const NAV_ACTIVE: u32 = 0x1f2937;
pub const NAV_HOVER: u32 = 0x374151;
pub const NAV_ICON_COLOR: u32 = 0x4b5563;
pub const NAV_ICON_ACTIVE: u32 = 0x818cf8;
pub const LOGO: u32 = 0x6366f1;
pub const BADGE_BG: u32 = 0xef4444;

pub const TOPBAR_BG: u32 = 0xffffff;
pub const INPUT_BG: u32 = 0xf9fafb;
pub const INPUT_BORDER: u32 = 0xd1d5db;
pub const PRIMARY: u32 = 0x4f46e5;
pub const PRIMARY_TEXT: u32 = 0xffffff;
pub const SECONDARY_BG: u32 = 0xffffff;
pub const SECONDARY_BORDER: u32 = 0xd1d5db;
pub const USER_COLOR: u32 = 0xf59e0b;

pub const SPARK: u32 = 0xc7d2fe;
pub const UP_BG: u32 = 0xdcfce7;
pub const UP_TEXT: u32 = 0x166534;
pub const DOWN_BG: u32 = 0xfee2e2;
pub const DOWN_TEXT: u32 = 0x991b1b;

pub const SEGMENT_TRACK: u32 = 0xf3f4f6;
pub const GRID: u32 = 0xeef0f3;
pub const BAR: u32 = 0x6366f1;
pub const BAR_PREVIOUS: u32 = 0xc7d2fe;
pub const SWITCH_OFF: u32 = 0xd1d5db;

pub const TABLE_HEADER_BG: u32 = 0xf9fafb;
pub const ROW_RULE: u32 = 0xf3f4f6;
pub const ROW_HOVER: u32 = 0xeef2ff;
pub const TRACK: u32 = 0xe5e7eb;
pub const MENU_HOVER: u32 = 0xf3f4f6;

/// The avatar colors of the customers.
pub const AVATAR_COLORS: [u32; 8] =
    [0xf87171, 0xfb923c, 0xfbbf24, 0x34d399, 0x22d3ee, 0x60a5fa, 0xa78bfa, 0xf472b6];
