use crate::*;

pub struct State {
    pub mode: Mode,
    pub page: Page,
    pub close_after_save: bool,
    pub recording: Option<ScSlot>,
    pub hover_delay: u32,
    pub sc_save: ScKey,
    pub sc_cancel: ScKey,
    pub sc_delete: ScKey,
    pub sc_quick: ScKey,
    pub tray_added: bool,
    pub tray_icon: HICON,
    pub wm_taskbar_created: u32,
    pub mutex: HANDLE,
    pub back_dc: HDC,
    pub back_bmp: HGDIOBJ,
    pub back_old: HGDIOBJ,
    pub back_w: i32,
    pub back_h: i32,
    pub hwnd: HWND,
    pub edit: HWND,
    pub edit_old_proc: isize,
    pub inst: HINSTANCE,
    pub folder: String,
    pub exe: String,
    pub exe_dir: String,
    pub scale: f32,
    pub cw: i32,
    pub ch: i32,
    pub font_page: HFONT,
    pub font_ui: HFONT,
    pub font_small: HFONT,
    pub font_btn: HFONT,
    pub font_mono: HFONT,
    pub font_mono_b: HFONT,
    pub font_tiny: HFONT,
    pub mcp_config: String,
    pub edit_bg: HBRUSH,
    pub hand_cursor: HCURSOR,
    pub arrow_cursor: HCURSOR,
    pub buttons: Vec<Btn>,
    pub hover: Option<usize>,
    pub pressed: Option<usize>,
    pub tracking: bool,
    pub mouse_x: i32,
    pub mouse_y: i32,
    pub explorer_on: bool,
    pub menu_on: bool,
    pub menu_busy: bool,
    pub update_busy: bool,
    pub update_latest: String,
    pub path_on: bool,
    pub autostart_on: bool,
    pub plugins: Vec<Plugin>,
    pub plugins_shown: usize,
    pub plugin_top: i32,
    pub mcp_top: i32,
    pub editor_card: RECT,
    pub editor_edit: RECT,
    pub note_exists: bool,
    pub status: String,
    pub status_ok: bool,
    pub edit_focused: bool,
    pub note_len: usize,
    // ---- 16ms SetTimer 驱动的纯 GDI 动画与即时反馈状态 ----
    pub t0: std::time::Instant,
    pub last_tick_ms: u64,
    pub timer_on: bool,
    pub sw_phys: std::collections::HashMap<u32, (f32, f32)>,
    pub path_drawer_open: bool,
    pub path_drawer_prog: f32,
    pub path_copied_until: u64,
    pub delay_dim: f32,
    pub nav_bar_pos: f32,
    pub nav_bar_from: f32,
    pub nav_bar_t: f32,
    pub page_anim_t: f32,
    pub plugin_scroll: i32,
    pub plugin_list_top: i32,
    pub plugin_list_bottom: i32,
    pub plugin_max_scroll: i32,
    pub plugin_detail_idx: Option<usize>,
    pub plugin_detail_prog: f32,
    pub plugin_undo: Option<(String, String, bool, u64)>,
    pub rec_state: u8, // 0 无/普通录制, 1 非法键红提示, 2 冲突琥珀提示, 3 录制成功短暂高亮
    pub rec_flash_until: u64,
    pub rec_flash_slot: Option<ScSlot>,
    pub rec_bad_key: Option<ScKey>,
    pub rec_preview: Option<ScKey>,
    pub rec_msg: String,
    pub sc_reset_until: u64,
    pub mcp_copied_until: u64,
    pub del_armed_until: u64,
    pub undo_until: u64,
    pub undo_text: String,
    pub save_anim_until: u64,
    pub close_pending_at: u64,
    // ---- v1.4 模块化与总览/外观扩展状态 ----
    pub ov_search: HWND,
    pub ov_search_focused: bool,
    pub ov_scroll: usize,
    pub ov_sel_path: String,
    pub ov_tab_undo: bool,
    pub ov_filter_tag: String,
    pub ov_stale_only: bool,
    pub ov_undo_sel_idx: Option<usize>,
    pub ov_copy_until: u64,
    pub ap_tab: u8,
    pub ap_scroll: usize,
    pub ap_sel_key: String,
    pub ai_prompt_copied_until: u64,
    pub click_x: i32,
    pub click_y: i32,
    pub ov_backlinks_mode: Option<String>,
    pub ed_hist_chips: Vec<String>,
    pub ed_links_parsed: Vec<String>,
}

impl State {
    pub fn px(&self, v: f32) -> i32 { (v * self.scale).round() as i32 }

    pub fn now_ms(&self) -> u64 { self.t0.elapsed().as_millis() as u64 }

    pub fn ensure_timer(&mut self) {
        if !self.timer_on && !self.hwnd.is_null() {
            unsafe { SetTimer(self.hwnd, TIMER_ANIM, 16, null()); }
            self.timer_on = true;
        }
    }

    pub fn start_switch_anim(&mut self, id: u32, from_on: bool) {
        self.sw_phys.insert(id, (if from_on { 1.0 } else { 0.0 }, 0.0));
        self.ensure_timer();
    }

    pub fn switch_visual(&self, id: u32, on: bool) -> (f32, f32) {
        match self.sw_phys.get(&id) {
            Some(&(p, v)) => (p, v),
            None => (if on { 1.0 } else { 0.0 }, 0.0),
        }
    }

    pub fn layout(&mut self) {
        // 动画期间 layout 可能重建按钮列表：先按按钮 ID 记录按下/悬停项，重建后恢复对应下标，
        // 避免下标漂移导致「按下 A 按钮、抬起命中 B 按钮」或点击丢失
        let pressed_id = self.pressed.and_then(|i| self.buttons.get(i)).map(|b| b.id);
        let hover_id = self.hover.and_then(|i| self.buttons.get(i)).map(|b| b.id);
        self.layout_inner();
        self.pressed = pressed_id.and_then(|id| self.buttons.iter().position(|b| b.id == id));
        self.hover = hover_id.and_then(|id| self.buttons.iter().position(|b| b.id == id));
    }

    pub fn layout_inner(&mut self) {
        self.buttons.clear();
        let w = self.cw;
        let h = self.ch;
        let now = self.now_ms();
        // 右上角窗口按钮（自绘标题栏）：最小化 / 关闭（避开顶部 9px 与四角 13px 缩放热区）
        let cbw = self.px(CHROME_BTN_W);
        let cbh = self.px(CHROME_BTN_H);
        let close_x = w - self.px(12.0) - cbw;
        let min_x = close_x - self.px(4.0) - cbw;
        let cy = self.px(10.0);
        self.buttons.push(Btn { x: min_x, y: cy, w: cbw, h: cbh, id: BTN_CHROME_MIN, label: "min", kind: BtnKind::Chrome, visible: true });
        self.buttons.push(Btn { x: close_x, y: cy, w: cbw, h: cbh, id: BTN_CHROME_CLOSE, label: "close", kind: BtnKind::Chrome, visible: true });

        if self.mode == Mode::Editor {
            // 紧凑排版：默认 420×272、最小 384×240；辅助行 22px 控件 + 5px 间距，自底向上锚定
            let cx = self.px(14.0);
            let cw = w - self.px(28.0);
            let btn_h = self.px(28.0);
            let btn_y = h - self.px(10.0) - btn_h;
            let card_top = self.px(54.0);
            let links_vis = !mod_is_hidden("ed_links");
            let hist_vis = !mod_is_hidden("ed_history");
            let rb_vis = !mod_is_hidden("ed_rollback");
            // 历史模块隐藏但回滚按钮开启时，仍保留独立行位，避免「回滚上次」与「+ 关联」重叠
            let hist_row_vis = hist_vis || rb_vis;

            let links_top = btn_y - self.px(32.0);
            let hist_top = if links_vis { links_top - self.px(27.0) } else { links_top };
            let aux_above = if hist_row_vis { hist_top } else if links_vis { links_top } else { btn_y - self.px(10.0) };
            let card_bottom = (aux_above - self.px(6.0)).max(card_top + self.px(64.0));
            self.editor_card = RECT { left: cx, top: card_top, right: cx + cw, bottom: card_bottom };
            // 输入框下方留 22px 底条，集中放状态文字 / 5秒撤销 / 字数进度，省掉外部独立状态行
            self.editor_edit = RECT {
                left: self.editor_card.left + self.px(10.0),
                top: self.editor_card.top + self.px(9.0),
                right: self.editor_card.right - self.px(10.0),
                bottom: (self.editor_card.bottom - self.px(23.0)).max(self.editor_card.top + self.px(34.0)),
            };
            // 路径行右侧「复制」文字链接（位于标题拖动带下方，不会误触窗口拖动）
            self.buttons.push(Btn {
                x: w - self.px(14.0) - self.px(38.0), y: self.px(32.0), w: self.px(38.0), h: self.px(18.0),
                id: BTN_COPY_ED_PATH, label: "复制", kind: BtnKind::Link, visible: true,
            });
            // 输入卡底条右侧：5 秒撤销链接（与字数统计并排）
            let footer_right = self.editor_card.right - self.px(10.0);
            self.buttons.push(Btn {
                x: footer_right - self.px(56.0) - self.px(4.0) - self.px(38.0), y: card_bottom - self.px(21.0), w: self.px(38.0), h: self.px(16.0),
                id: BTN_ED_UNDO, label: "撤销", kind: BtnKind::Link, visible: self.undo_until > now,
            });

            // 关联行：22px 高紧凑按钮，「+ 关联」靠右
            if links_vis {
                let add_w = self.px(56.0);
                let add_x = cx + cw - add_w;
                let lbl_w = self.px(32.0);
                let mut lx = cx + lbl_w;
                let nlinks = self.ed_links_parsed.len().min(2);
                for j in 0..nlinks {
                    let bw = self.px(64.0);
                    if lx + bw > add_x - self.px(6.0) { break; }
                    self.buttons.push(Btn { x: lx, y: links_top, w: bw, h: self.px(22.0), id: BTN_ED_LINK_OPEN_BASE + j as u32, label: "打开关联", kind: BtnKind::Custom, visible: true });
                    lx += bw + self.px(5.0);
                }
                self.buttons.push(Btn { x: add_x, y: links_top, w: add_w, h: self.px(22.0), id: BTN_ED_LINK_ADD, label: "+ 关联", kind: BtnKind::Secondary, visible: true });
            }
            // 历史/常用胶囊与「回滚上次」：22px 高紧凑胶囊
            let row_y = hist_top;
            let right_edge = cx + cw;
            if rb_vis {
                self.buttons.push(Btn { x: right_edge - self.px(64.0), y: row_y, w: self.px(64.0), h: self.px(22.0), id: BTN_ED_ROLLBACK, label: "回滚上次", kind: BtnKind::Link, visible: true });
            }
            if hist_vis {
                let lbl_w = self.px(68.0);
                let mut hx = cx + lbl_w;
                let chip_h = self.px(22.0);
                let max_right = if rb_vis { right_edge - self.px(70.0) } else { right_edge };
                for j in 0..self.ed_hist_chips.len().min(3) {
                    let s = &self.ed_hist_chips[j];
                    let short_len = s.chars().count().min(8) as i32;
                    let bw = (self.px(28.0) + short_len * self.px(12.0)).min(self.px(140.0)).max(self.px(52.0));
                    if hx + bw > max_right { break; }
                    self.buttons.push(Btn { x: hx, y: row_y, w: bw, h: chip_h, id: BTN_ED_HIST_BASE + j as u32, label: "历史/常用", kind: BtnKind::Custom, visible: true });
                    hx += bw + self.px(5.0);
                }
            }

            let bw_del = self.px(86.0);
            let bw_save = self.px(72.0);
            let bw_cancel = self.px(60.0);
            let x_save = cx + cw - bw_save;
            let x_cancel = x_save - self.px(6.0) - bw_cancel;
            self.buttons.push(Btn { x: cx, y: btn_y, w: bw_del, h: btn_h, id: BTN_DELETE, label: "删除备注", kind: BtnKind::Danger, visible: self.note_exists || self.del_armed_until > now });
            self.buttons.push(Btn { x: x_cancel, y: btn_y, w: bw_cancel, h: btn_h, id: BTN_CANCEL, label: "取消", kind: BtnKind::Secondary, visible: true });
            self.buttons.push(Btn { x: x_save, y: btn_y, w: bw_save, h: btn_h, id: BTN_SAVE, label: "保存", kind: BtnKind::Primary, visible: true });
            return;
        }

        // 侧栏悬浮岛内的导航项
        let nav_x = self.px(NAV_X);
        let nav_w = self.px(SIDEBAR_W - NAV_X * 2.0);
        let nav_h = self.px(NAV_H);
        let nav_gap = self.px(NAV_GAP);
        let mut ny = self.px(NAV_TOP);
        for p in PAGES.iter() {
            self.buttons.push(Btn { x: nav_x, y: ny, w: nav_w, h: nav_h, id: BTN_NAV_BASE + *p as u32, label: "", kind: BtnKind::Nav, visible: true });
            ny += nav_h + nav_gap;
        }
        // 左下角深色模式开关
        let dm_side_r = self.px(SIDEBAR_W - 10.0);
        self.buttons.push(Btn {
            x: self.px(20.0), y: h - self.px(76.0), w: dm_side_r - self.px(20.0), h: self.px(30.0),
            id: BTN_DARK_MODE, label: "深色模式", kind: BtnKind::Secondary, visible: true,
        });
        // 内容区
        let cx = self.px(SIDEBAR_W + CONTENT_PAD_X);
        let cw = w - cx - self.px(CONTENT_PAD_X);
        let page_dy = ((1.0 - self.page_anim_t.clamp(0.0, 1.0)) * 6.0 * self.scale).round() as i32;
        match self.page {
            Page::General => {
                let rh = self.px(CARD_H);
                let gap = self.px(CARD_GAP);
                let mut y = self.px(PAGE_TOP) + page_dy;
                let keys = mod_visible_ordered(&["gen_explorer", "gen_delay", "gen_menu", "gen_path", "gen_close_save"]);
                for key in keys {
                    let id = match key.as_str() {
                        "gen_explorer" => BTN_ROW_EXPLORER,
                        "gen_delay" => BTN_ROW_HOVERDELAY,
                        "gen_menu" => BTN_ROW_MENU,
                        "gen_path" => BTN_ROW_PATH,
                        "gen_close_save" => BTN_ROW_CLOSESAVE,
                        _ => continue,
                    };
                    let row_top = y;
                    self.buttons.push(Btn { x: cx, y, w: cw, h: rh, id, label: "", kind: BtnKind::Row, visible: true });
                    if id == BTN_ROW_HOVERDELAY {
                        let sb = self.px(STEP_BTN);
                        let sv = self.px(STEP_VAL);
                        let sy = row_top + (rh - sb) / 2;
                        let plus_x = cx + cw - self.px(18.0) - sb;
                        let minus_x = plus_x - sv - sb;
                        self.buttons.push(Btn { x: minus_x, y: sy, w: sb, h: sb, id: BTN_HOVER_MINUS, label: "-", kind: BtnKind::Secondary, visible: true });
                        self.buttons.push(Btn { x: minus_x + sb, y: sy, w: sv, h: sb, id: BTN_ROW_HOVERDELAY, label: "val", kind: BtnKind::Secondary, visible: true });
                        self.buttons.push(Btn { x: plus_x, y: sy, w: sb, h: sb, id: BTN_HOVER_PLUS, label: "+", kind: BtnKind::Secondary, visible: true });
                    }
                    if id == BTN_ROW_PATH {
                        let sw_x = cx + cw - self.px(18.0) - self.px(SWITCH_W);
                        let lw = self.px(48.0);
                        let lh = self.px(26.0);
                        self.buttons.push(Btn {
                            x: sw_x - self.px(10.0) - lw, y: row_top + (rh - lh) / 2, w: lw, h: lh,
                            id: BTN_PATH_USAGE, label: "用法", kind: BtnKind::Link, visible: true,
                        });
                        let extra = (self.path_drawer_prog.clamp(0.0, 1.0) * self.px(62.0) as f32).round() as i32;
                        if self.path_drawer_open || self.path_drawer_prog > 0.01 {
                            let bw = self.px(72.0);
                            let bh = self.px(24.0);
                            self.buttons.push(Btn {
                                x: cx + cw - self.px(14.0) - bw, y: row_top + rh + self.px(15.0), w: bw, h: bh,
                                id: BTN_PATH_COPY, label: "复制命令", kind: BtnKind::Secondary, visible: extra >= self.px(40.0),
                            });
                        }
                    }
                    y = row_top + rh + gap;
                    if id == BTN_ROW_PATH {
                        y += (self.path_drawer_prog.clamp(0.0, 1.0) * self.px(62.0) as f32).round() as i32;
                    }
                }
                if !mod_is_hidden("gen_update") {
                    self.buttons.push(Btn {
                        x: cx, y, w: self.px(120.0), h: self.px(34.0),
                        id: BTN_CHECK_UPDATE, label: "检查更新", kind: BtnKind::Secondary, visible: true,
                    });
                }
            }
            Page::Shortcuts => {
                let rh = self.px(CARD_H);
                let gap = self.px(CARD_GAP);
                let mut y = self.px(PAGE_TOP) + page_dy;
                let keys = mod_visible_ordered(&["sc_save", "sc_cancel", "sc_delete", "sc_quick"]);
                for key in keys {
                    let id = match key.as_str() {
                        "sc_save" => BTN_ROW_SC_SAVE,
                        "sc_cancel" => BTN_ROW_SC_CANCEL,
                        "sc_delete" => BTN_ROW_SC_DELETE,
                        "sc_quick" => BTN_ROW_SC_QUICK,
                        _ => continue,
                    };
                    self.buttons.push(Btn { x: cx, y, w: cw, h: rh, id, label: "", kind: BtnKind::Row, visible: true });
                    y += rh + gap;
                }
                self.buttons.push(Btn { x: cx, y, w: self.px(112.0), h: self.px(34.0), id: BTN_SC_RESET, label: "恢复默认", kind: BtnKind::Secondary, visible: true });
            }
            Page::Startup => {
                let rh = self.px(CARD_H);
                let y = self.px(PAGE_TOP) + page_dy;
                let autostart_vis = !mod_is_hidden("st_autostart");
                if autostart_vis {
                    self.buttons.push(Btn { x: cx, y, w: cw, h: rh, id: BTN_ROW_AUTOSTART, label: "", kind: BtnKind::Row, visible: true });
                }
                self.plugin_top = if autostart_vis { y + rh + self.px(18.0) } else { y };
                if mod_is_hidden("st_plugins") {
                    self.plugin_list_top = self.plugin_top;
                    self.plugin_list_bottom = self.plugin_top;
                    self.plugin_max_scroll = 0;
                    self.plugin_scroll = 0;
                    self.plugins_shown = 0;
                } else {
                    let pbw = self.px(112.0);
                    let pbh = self.px(30.0);
                    self.buttons.push(Btn { x: cx + cw - pbw, y: self.plugin_top, w: pbw, h: pbh, id: BTN_PLUGIN_FILE, label: "导入插件 ▾", kind: BtnKind::Secondary, visible: true });
                    let list_top = self.plugin_top + self.px(38.0);
                    let mut list_bottom = h - self.px(66.0);
                    let undo_active = self.plugin_undo.as_ref().map(|u| u.3 > now).unwrap_or(false);
                    if undo_active {
                        list_bottom -= self.px(38.0);
                    }
                    self.plugin_list_top = list_top;
                    self.plugin_list_bottom = list_bottom;
                    let prh = self.px(PLUGIN_ROW_H);
                    let pgap = self.px(PLUGIN_ROW_GAP);
                    let n = self.plugins.len();
                    let mut total_h = 0i32;
                    for i in 0..n {
                        total_h += prh + pgap;
                        if self.plugin_detail_idx == Some(i) {
                            total_h += (self.plugin_detail_prog.clamp(0.0, 1.0) * self.px(48.0) as f32).round() as i32;
                        }
                    }
                    if n > 0 { total_h -= pgap; }
                    let max_scroll = (total_h - (list_bottom - list_top)).max(0);
                    self.plugin_max_scroll = max_scroll;
                    self.plugin_scroll = self.plugin_scroll.clamp(0, max_scroll);
                    let mut cursor = list_top;
                    let mut shown = 0usize;
                    for i in 0..n {
                        let row_y = cursor - self.plugin_scroll;
                        let extra = if self.plugin_detail_idx == Some(i) {
                            (self.plugin_detail_prog.clamp(0.0, 1.0) * self.px(48.0) as f32).round() as i32
                        } else { 0 };
                        let fully_visible = row_y >= list_top && row_y + prh <= list_bottom;
                        self.buttons.push(Btn { x: cx, y: row_y, w: cw, h: prh, id: BTN_PLUGIN_BASE + i as u32, label: "", kind: BtnKind::Row, visible: fully_visible });
                        if fully_visible {
                            let sw_x = cx + cw - self.px(18.0) - self.px(SWITCH_W);
                            let dw = self.px(44.0);
                            let dh = self.px(24.0);
                            let detail_x = sw_x - self.px(12.0) - dw;
                            self.buttons.push(Btn { x: detail_x, y: row_y + (prh - dh) / 2, w: dw, h: dh, id: BTN_PLUGIN_DETAIL_BASE + i as u32, label: "详情", kind: BtnKind::Link, visible: true });
                            let rm_w = self.px(PLUGIN_REMOVE_W);
                            let rm_h = self.px(PLUGIN_REMOVE_H);
                            self.buttons.push(Btn { x: detail_x - self.px(4.0) - rm_w, y: row_y + (prh - rm_h) / 2, w: rm_w, h: rm_h, id: BTN_PLUGIN_REMOVE_BASE + i as u32, label: "移除", kind: BtnKind::Link, visible: true });
                            if extra >= self.px(40.0) {
                                let cpw = self.px(64.0);
                                self.buttons.push(Btn {
                                    x: cx + cw - self.px(16.0) - cpw, y: row_y + prh + self.px(11.0), w: cpw, h: self.px(24.0),
                                    id: PAGE_BTN_EXTRA_BASE + i as u32, label: "复制路径", kind: BtnKind::Link, visible: true,
                                });
                            }
                        }
                        if row_y + prh > list_top && row_y < list_bottom {
                            shown += 1;
                        }
                        cursor += prh + pgap + extra;
                    }
                    self.plugins_shown = shown;
                    if undo_active {
                        let uw = self.px(56.0);
                        let uh = self.px(24.0);
                        self.buttons.push(Btn {
                            x: cx + cw - self.px(10.0) - uw, y: list_bottom + self.px(8.0), w: uw, h: uh,
                            id: BTN_PLUGIN_UNDO, label: "撤销", kind: BtnKind::Link, visible: true,
                        });
                    }
                }
            }
            Page::Mcp => {
                self.mcp_top = self.px(PAGE_TOP) + page_dy;
                // 右上两颗并排按钮：「复制 AI 提示词」（主色）与「复制配置」（次色）
                let wa = self.px(128.0);
                let wm = self.px(96.0);
                let bh = self.px(30.0);
                let xr_ai = cx + cw - self.px(16.0) - wa;
                let xr_m = xr_ai - self.px(8.0) - wm;
                self.buttons.push(Btn {
                    x: xr_m, y: self.mcp_top + self.px(12.0), w: wm, h: bh,
                    id: BTN_COPY_MCP, label: "复制配置", kind: BtnKind::Secondary, visible: true,
                });
                self.buttons.push(Btn {
                    x: xr_ai, y: self.mcp_top + self.px(12.0), w: wa, h: bh,
                    id: BTN_COPY_AI_PROMPT, label: "复制 AI 提示词", kind: BtnKind::Primary, visible: true,
                });
            }
            Page::Overview => layout_overview(self, page_dy),
            Page::Appearance => layout_appearance(self, page_dy),
        }
        sync_overview_search_box(self);
    }
    pub fn hit(&self, x: i32, y: i32) -> Option<usize> {
        // 逆序遍历：后加入（后绘制、位于上层）的按钮优先命中，供卡片内嵌步进按钮使用
        for (i, b) in self.buttons.iter().enumerate().rev() {
            if b.visible && x >= b.x && x < b.x + b.w && y >= b.y && y < b.y + b.h {
                return Some(i);
            }
        }
        None
    }
}

