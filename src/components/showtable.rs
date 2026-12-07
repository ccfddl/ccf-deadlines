use crate::components::batch_subscription_modal::BatchSubscriptionModal;
use crate::components::checkbox_button::*;
use crate::components::conf::ConfItem;
use crate::components::conf::*;
use crate::components::conference_controls::{ConferenceControls, ToolbarActions, ToolbarClock};
use crate::components::countdown::{CountDown, urgency_class_for, use_interval};
use crate::components::email_reminders::EmailReminderModal;
use crate::components::favorites::FavoritesContext;
use crate::components::favorites_timeline::FavoritesTimelineModal;
use crate::components::message_wall::MessageWallModal;
use crate::components::site_footer::SiteFooterLinks;
use crate::components::subscription_modal::*;
use crate::components::timeline::TimeLine;
use crate::components::timezone::*;
use chrono::{DateTime, Datelike, Duration, FixedOffset, NaiveDate, Utc};
use leptos::prelude::*;
use serde_json;
use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;
use thaw::*;
use urlencoding::encode;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;
use web_sys::{console, window};

#[component]
pub fn ShowTable(
    use_english: RwSignal<bool>,
    show_favorites_timeline: RwSignal<bool>,
    show_batch_subscription: RwSignal<bool>,
    show_email_reminders: RwSignal<bool>,
) -> impl IntoView {
    let favorites = expect_context::<FavoritesContext>();
    // switch
    let show_past = RwSignal::new(
        get_from_local_storage("show_past")
            .as_deref()
            .and_then(|s| s.parse::<bool>().ok())
            .unwrap_or(false),
    );
    let submission_only = RwSignal::new(
        get_from_local_storage("submission_only")
            .as_deref()
            .and_then(|value| value.parse::<bool>().ok())
            .unwrap_or(false),
    );

    // checkbox
    let sub_list = RwSignal::new(get_categories());
    let stored_check_list: HashSet<String> = get_from_local_storage("types")
        .and_then(|data| serde_json::from_str(&data).ok())
        .unwrap_or_default();
    let all_categories: HashSet<String> = sub_list
        .get_untracked()
        .iter()
        .map(|item| item.sub.clone())
        .collect();
    let cached_check_list = if stored_check_list == all_categories {
        HashSet::new()
    } else {
        stored_check_list
    };
    let check_list = RwSignal::new(cached_check_list);
    // input
    let input_value =
        RwSignal::new(get_from_local_storage("conference_search").unwrap_or_default());

    // checkboxbutton
    let mut cached_rank_list: HashSet<String> = get_from_local_storage("ranks")
        .and_then(|data| serde_json::from_str(&data).ok())
        .unwrap_or_else(|| HashSet::new());
    normalize_rank_filter_selection(&mut cached_rank_list);
    let rank_list = RwSignal::new(cached_rank_list);
    let mut cached_core_rank_list: HashSet<String> = get_from_local_storage("core_ranks")
        .and_then(|data| serde_json::from_str(&data).ok())
        .unwrap_or_else(|| HashSet::new());
    normalize_rank_filter_selection(&mut cached_core_rank_list);
    let core_rank_list = RwSignal::new(cached_core_rank_list);
    let mut cached_thcpl_rank_list: HashSet<String> = get_from_local_storage("thcpl_ranks")
        .and_then(|data| serde_json::from_str(&data).ok())
        .unwrap_or_else(|| HashSet::new());
    normalize_rank_filter_selection(&mut cached_thcpl_rank_list);
    let thcpl_rank_list = RwSignal::new(cached_thcpl_rank_list);
    let open_dropdown = RwSignal::new(None::<String>);

    // Favorites are account-scoped and loaded from the Cloudflare D1 API.
    let like_list = favorites.starred;

    let show_subscription_modal = RwSignal::new(false);
    let show_message_wall = RwSignal::new(false);
    let show_conf_detail = RwSignal::new(false);
    let selected_conf = RwSignal::new(None::<ConfItem>);
    let is_list_view = RwSignal::new(
        get_from_local_storage("conference_view")
            .as_deref()
            .map(|view| view == "list")
            .unwrap_or(false),
    );
    let sort_by_stars = RwSignal::new(
        get_from_local_storage("sort_by_stars")
            .as_deref()
            .and_then(|value| value.parse::<bool>().ok())
            .unwrap_or(false),
    );

    // pagination
    let page = RwSignal::new(1);
    let page_size = RwSignal::new(12);
    let page_count = RwSignal::new(1);
    let is_filter_change = RwSignal::new(false);

    // table
    let raw_conferences = RwSignal::new(Vec::<Conference>::new());
    let conference_load_attempt = RwSignal::new(0u32);
    let conferences_loading = RwSignal::new(true);
    let conference_load_failed = RwSignal::new(false);
    let all_conf_list = RwSignal::new(Vec::<ConfItem>::new());
    let acceptance_rates = RwSignal::new(AcceptanceRateMap::new());
    let acceptance_buckets_loaded = RwSignal::new(HashSet::<u32>::new());
    let acceptance_buckets_pending = RwSignal::new(HashSet::<u32>::new());
    let archive_path = RwSignal::new(None::<String>);
    let archive_requested = RwSignal::new(false);
    let base_time = RwSignal::new(None::<DateTime<Utc>>);
    let next_status_transition = RwSignal::new(None::<DateTime<Utc>>);
    let status_revision = RwSignal::new(0u64);
    let base_time_input = RwSignal::new(String::new());
    let base_time_editing = RwSignal::new(false);
    let base_time_input_ref = NodeRef::<leptos::html::Input>::new();

    // timezone
    let browser_time_zone = RwSignal::new(get_timezone_name().unwrap_or_else(|| "UTC".to_string()));
    let stored_timezone = get_from_local_storage("display_timezone")
        .filter(|value| is_supported_display_timezone(value, &browser_time_zone.get_untracked()))
        .unwrap_or_else(|| browser_time_zone.get_untracked());
    let selected_timezone = RwSignal::new(stored_timezone.clone());
    let time_zone = RwSignal::new(stored_timezone);

    use_interval(1_000, move || {
        if base_time.get_untracked().is_none() {
            let now = Utc::now();
            if next_status_transition
                .get_untracked()
                .is_some_and(|transition| transition <= now)
            {
                // Rebuild only at deadline boundaries, including conference opening.
                next_status_transition.set(None);
                status_revision.update(|revision| *revision = revision.wrapping_add(1));
            }
            if !base_time_editing.get_untracked() {
                base_time_input.set(format_datetime_local(
                    now,
                    &selected_timezone.get_untracked(),
                ));
            }
        }
    });

    Effect::new(move |_| {
        let _ = check_list.get();
        let _ = input_value.get();
        let _ = rank_list.get();
        let _ = core_rank_list.get();
        let _ = thcpl_rank_list.get();
        let _ = show_past.get();
        let _ = submission_only.get();
        let _ = sort_by_stars.get();

        if is_filter_change.get_untracked() {
            page.set(1);
        } else {
            is_filter_change.set(true);
        }
    });

    Effect::new(move |_| {
        set_in_local_storage("show_past", &show_past.get().to_string());
        set_in_local_storage("submission_only", &submission_only.get().to_string());
        set_in_local_storage("types", &serde_json::to_string(&check_list.get()).unwrap());
        set_in_local_storage("ranks", &serde_json::to_string(&rank_list.get()).unwrap());
        set_in_local_storage(
            "core_ranks",
            &serde_json::to_string(&core_rank_list.get()).unwrap(),
        );
        set_in_local_storage(
            "thcpl_ranks",
            &serde_json::to_string(&thcpl_rank_list.get()).unwrap(),
        );
    });

    Effect::new(move |_| {
        set_in_local_storage("conference_search", &input_value.get());
    });

    Effect::new(move |_| {
        let selection = selected_timezone.get();
        set_in_local_storage("display_timezone", &selection);
        time_zone.set(selection.clone());
        base_time_input.set(format_datetime_local(
            base_time.get_untracked().unwrap_or_else(Utc::now),
            &selection,
        ));
    });

    Effect::new(move |_| {
        set_in_local_storage(
            "conference_view",
            if is_list_view.get() { "list" } else { "cards" },
        );
    });

    Effect::new(move |_| {
        set_in_local_storage("sort_by_stars", &sort_by_stars.get().to_string());
    });

    Effect::new(move || {
        let _ = conference_load_attempt.get();
        conferences_loading.set(true);
        conference_load_failed.set(false);
        spawn_local(async move {
            let Some(base_url) = browser_origin() else {
                conference_load_failed.set(true);
                conferences_loading.set(false);
                return;
            };
            match fetch_initial_conf(&base_url).await {
                Ok(data) => {
                    raw_conferences.set(data.conferences);
                    archive_path.set(data.archive);
                }
                Err(error) => {
                    console::error_1(&format!("Error: {error:?}").into());
                    conference_load_failed.set(true);
                }
            }
            conferences_loading.set(false);
        });
    });

    Effect::new(move |_| {
        let path = archive_path.get();
        let needs_history = show_past.get()
            || base_time.get().is_some()
            || raw_conferences.with(|conferences| {
                like_list.with(|likes| {
                    likes.iter().any(|id| {
                        !conferences.iter().any(|conference| {
                            conference.confs.iter().any(|edition| &edition.id == id)
                        })
                    })
                })
            });
        let Some(path) = path else {
            return;
        };
        if !needs_history || archive_requested.get_untracked() {
            return;
        }
        archive_requested.set(true);
        spawn_local(async move {
            let Some(base_url) = browser_origin() else {
                return;
            };
            match fetch_archive_conf(&base_url, &path).await {
                Ok(conferences) => {
                    raw_conferences.update(|current| merge_conferences(current, conferences));
                    archive_path.set(None);
                }
                Err(error) => {
                    archive_requested.set(false);
                    console::error_1(
                        &format!("Error loading conference history: {error:?}").into(),
                    );
                }
            }
        });
    });

    Effect::new(move |_| {
        if !show_conf_detail.get() {
            return;
        }
        let Some(conference) = selected_conf.get() else {
            return;
        };
        let bucket = acceptance_bucket(&conference.title);
        if acceptance_buckets_loaded.with_untracked(|loaded| loaded.contains(&bucket))
            || acceptance_buckets_pending.with_untracked(|pending| pending.contains(&bucket))
        {
            return;
        }
        acceptance_buckets_pending.update(|pending| {
            pending.insert(bucket);
        });
        spawn_local(async move {
            let Some(base_url) = browser_origin() else {
                acceptance_buckets_pending.update(|pending| {
                    pending.remove(&bucket);
                });
                return;
            };
            match fetch_conference_acc(&base_url, &conference.title).await {
                Ok(all_acc) => {
                    acceptance_rates
                        .update(|rates| {
                            rates.extend(build_acceptance_rate_map(
                                all_acc,
                                &raw_conferences.get_untracked(),
                            ));
                        });
                    let rates = acceptance_rates.get_untracked();
                    acceptance_buckets_loaded.update(|loaded| {
                        loaded.insert(bucket);
                    });
                    selected_conf.update(|selected| {
                        if let Some(item) = selected {
                            apply_acceptance_rate(item, &rates);
                        }
                    });
                }
                Err(error) => {
                    console::error_1(&format!("Error loading acceptance rates: {error:?}").into());
                }
            }
            acceptance_buckets_pending.update(|pending| {
                pending.remove(&bucket);
            });
        });
    });

    Effect::new(move |_| {
        let conferences = raw_conferences.get();
        if conferences.is_empty() {
            return;
        }

        let selected_id = selected_conf
            .get_untracked()
            .as_ref()
            .map(|item| item.id.clone());
        let _ = status_revision.get();
        let reference_time = base_time.get().unwrap_or_else(Utc::now);
        // Opening still expires an unannounced edition, even when its marker is hidden.
        let next_opening_transition = conferences
            .iter()
            .flat_map(|conference| &conference.confs)
            .filter_map(|edition| {
                parse_deadline_to_rfc3339(edition.opening.as_deref()?, &edition.timezone)
                    .and_then(|value| DateTime::parse_from_rfc3339(&value).ok())
                    .map(|value| value.with_timezone(&Utc))
            })
            .filter(|instant| *instant > reference_time)
            .min();
        let items = build_conf_items(
            conferences,
            &sub_list.get_untracked(),
            &like_list.get_untracked(),
            &acceptance_rates.get(),
            &selected_timezone.get(),
            reference_time,
            submission_only.get(),
        );
        next_status_transition.set(
            items
                .iter()
                .filter(|item| item.status != "FIN")
                .flat_map(|item| item.ddls.iter().chain(item.opening.iter()))
                .map(|point| point.timepoint.with_timezone(&Utc))
                .filter(|instant| *instant > reference_time)
                .chain(next_opening_transition)
                .min(),
        );

        if let Some(selected_id) = selected_id {
            selected_conf.set(items.iter().find(|item| item.id == selected_id).cloned());
        }
        all_conf_list.set(items);
    });

    Effect::new(move |_| {
        let likes = like_list.get();
        all_conf_list.update(|items| {
            for item in items {
                item.is_like = likes.contains(&item.id);
            }
        });
        selected_conf.update(|selected| {
            if let Some(item) = selected {
                item.is_like = likes.contains(&item.id);
            }
        });
    });

    let paginated_list = Memo::new(move |_| {
        all_conf_list.with(|conferences| {
            let mut filtered_list: Vec<&ConfItem> = conferences.iter().collect();

            if !show_past.get() {
                filtered_list.retain(|item| item.status != "FIN");
            }

            // Filtering
            let checkbox_val = check_list.get();
            if !checkbox_val.is_empty() {
                filtered_list.retain(|item| checkbox_val.contains(&item.sub.to_uppercase()));
            }

            let rank_val = rank_list.get();
            if !rank_val.is_empty() {
                filtered_list.retain(|item| rank_val.contains(&item.rank));
            }
            let core_rank_val = core_rank_list.get();
            if !core_rank_val.is_empty() {
                filtered_list.retain(|item| {
                    let core_rank = item.corerank.as_deref().unwrap_or("N");
                    core_rank_val.contains(core_rank)
                });
            }
            let thcpl_rank_val = thcpl_rank_list.get();
            if !thcpl_rank_val.is_empty() {
                filtered_list.retain(|item| {
                    let thcpl_rank = item.thcplrank.as_deref().unwrap_or("N");
                    thcpl_rank_val.contains(thcpl_rank)
                });
            }

            let input_val = input_value.get();
            if !input_val.is_empty() {
                let input_lower = input_val.to_lowercase();
                filtered_list.retain(|item| {
                    item.id.to_lowercase().contains(&input_lower)
                        || item.title.to_lowercase().contains(&input_lower)
                });
            }

            // Sorting and Grouping
            let mut run_list: Vec<_> = filtered_list
                .iter()
                .copied()
                .filter(|item| item.status == "RUN")
                .collect();
            let tbd_list: Vec<_> = filtered_list
                .iter()
                .copied()
                .filter(|item| item.status == "TBD")
                .collect();
            let mut fin_list: Vec<_> = filtered_list
                .iter()
                .copied()
                .filter(|item| item.status == "FIN")
                .collect();

            run_list.sort_by(|a, b| a.remain.cmp(&b.remain));
            fin_list.sort_by(|a, b| b.year.cmp(&a.year));

            let mut all_list = Vec::new();
            all_list.extend(run_list);
            all_list.extend(tbd_list);
            all_list.extend(fin_list);
            if sort_by_stars.get() {
                let counts = favorites.counts.get();
                all_list.sort_by_key(|conf| {
                    star_count_sort_key(
                        &conf.status,
                        counts.get(&conf.id).copied().unwrap_or_default(),
                    )
                });
            } else {
                all_list.sort_by_key(|conf| favorite_sort_group(&conf.status, conf.is_like));
            }
            let final_list = all_list;

            // Pagination
            let total_count = final_list.len();
            let page_val = page.get();
            let page_size_val = page_size.get();
            let start = (page_val - 1) as usize * page_size_val as usize;
            let end = (start + page_size_val as usize).min(total_count);
            page_count.set((total_count + page_size_val - 1) / page_size_val);

            let paginated_list: Vec<ConfItem> = if start < total_count {
                final_list[start..end]
                    .iter()
                    .map(|item| (*item).clone())
                    .collect()
            } else {
                Vec::new()
            };

            paginated_list
        })
    });

    view! {
        <section>
            <ConferenceControls
                use_english categories=sub_list selected=check_list search=input_value
                rank_list core_rank_list thcpl_rank_list selected_timezone
                browser_timezone=browser_time_zone.get_untracked() open_dropdown show_past=Some(show_past)
                submission_only=Some(submission_only)
            >
                <ToolbarClock slot>
                    <div class=move || {
                        if base_time.get().is_some() {
                            "toolbar-base-time is-custom"
                        } else {
                            "toolbar-base-time"
                        }
                    }>
                        <button
                            type="button"
                            class="toolbar-base-time-trigger"
                            aria-label=move || if use_english.get() {
                                "Set countdown base time"
                            } else {
                                "设置倒计时基准时间"
                            }
                            on:click=move |_| {
                                if let Some(input) = base_time_input_ref.get() {
                                    let element: &web_sys::HtmlElement = input.unchecked_ref();
                                    let _ = element.focus();
                                    if input.show_picker().is_err() {
                                        base_time_editing.set(false);
                                    }
                                }
                            }
                        >
                            <strong class="toolbar-base-time-value">
                                {move || format_base_time_display(&base_time_input.get())}
                            </strong>
                        </button>
                        <input
                            node_ref=base_time_input_ref
                            id="base-time-input"
                            type="datetime-local"
                            step="1"
                            tabindex="-1"
                            lang=move || if use_english.get() { "en" } else { "zh-CN" }
                            prop:value=move || base_time_input.get()
                            aria-label=move || if use_english.get() {
                                "Set countdown base time"
                            } else {
                                "设置倒计时基准时间"
                            }
                            on:focus=move |_| base_time_editing.set(true)
                            on:input=move |event| {
                                base_time_input.set(event_target_value(&event));
                            }
                            on:change=move |event| {
                                base_time_editing.set(false);
                                let value = event_target_value(&event);
                                if value.trim().is_empty() {
                                    base_time.set(None);
                                    base_time_input.set(format_datetime_local(
                                        Utc::now(),
                                        &selected_timezone.get_untracked(),
                                    ));
                                    page.set(1);
                                } else if let Some(parsed) = parse_datetime_local(
                                    &value,
                                    &selected_timezone.get_untracked(),
                                ) {
                                    base_time_input.set(value);
                                    base_time.set(Some(parsed));
                                    page.set(1);
                                }
                            }
                            on:blur=move |_| base_time_editing.set(false)
                        />
                    </div>
                </ToolbarClock>
                <ToolbarActions slot>
                    <span class="star-sort-control" class:is-active=move || sort_by_stars.get()>
                        <Button
                            class="star-sort-toggle"
                            size=ButtonSize::Small
                            appearance=ButtonAppearance::Subtle
                            on_click=move |_| sort_by_stars.update(|value| *value = !*value)
                            attr:aria-pressed=move || sort_by_stars.get().to_string()
                            attr:title=move || if use_english.get() {
                                "Sort by star count, highest first"
                            } else {
                                "按收藏星数从高到低排序"
                            }
                        >
                            <Icon icon=icondata::BsStarFill style="margin-right: 4px;" />
                            {move || if use_english.get() { "Most starred" } else { "最多收藏" }}
                        </Button>
                    </span>
                    <Button
                        class="view-mode-toggle"
                        size=ButtonSize::Small
                        appearance=ButtonAppearance::Subtle
                        on_click=move |_| is_list_view.update(|value| *value = !*value)
                        attr:title=move || {
                            if use_english.get() {
                                "switch UI"
                            } else if is_list_view.get() {
                                "切换新版UI"
                            } else {
                                "切换旧版UI"
                            }
                        }
                    >
                        {move || {
                            if is_list_view.get() {
                                view! { <Icon icon=icondata::BsGrid style="margin-right: 4px;" /> }
                                    .into_any()
                            } else {
                                view! { <Icon icon=icondata::BsList style="margin-right: 4px;" /> }
                                    .into_any()
                            }
                        }}
                        {move || {
                            if use_english.get() {
                                "switch UI"
                            } else if is_list_view.get() {
                                "切换新版UI"
                            } else {
                                "切换旧版UI"
                            }
                        }}
                    </Button>
                    <Button
                        size=ButtonSize::Small
                        appearance=ButtonAppearance::Subtle
                        on_click=move |_| show_message_wall.set(true)
                    >
                        <Icon icon=icondata::BsChatDots style="margin-right: 4px;" />
                        {move || if use_english.get() { "Wall" } else { "吹水墙" }}
                    </Button>
                    <Button
                        size=ButtonSize::Small
                        appearance=ButtonAppearance::Subtle
                        on_click=move |_| show_subscription_modal.set(true)
                    >
                        <Icon icon=icondata::AiCalendarOutlined style="margin-right: 4px;" />
                        {move || if use_english.get() { "Subscribe" } else { "订阅" }}
                    </Button>
                </ToolbarActions>
            </ConferenceControls>

            <SubscriptionModal
                show=show_subscription_modal
                use_english=use_english
                check_list=check_list
                rank_list=rank_list
                core_rank_list=core_rank_list
                thcpl_rank_list=thcpl_rank_list
            />

            <MessageWallModal show=show_message_wall use_english=use_english />

            <FavoritesTimelineModal
                show=show_favorites_timeline
                use_english=use_english
                conferences=all_conf_list
                reference_time=base_time
                display_timezone=time_zone
            />

            <BatchSubscriptionModal
                show=show_batch_subscription
                use_english=use_english
                conferences=raw_conferences
            />

            <EmailReminderModal show=show_email_reminders use_english=use_english />

            <Dialog open=show_conf_detail>
                <DialogSurface class="conference-detail-dialog">
                    <DialogBody>
                        <Show when=move || selected_conf.get().is_some()>
                            {move || {
                                selected_conf.get().map(|conf| {
                                    let only_submissions = submission_only.get();
                                    let is_tbd = conf.status == "TBD";
                                    let display_timezone = time_zone.get();
                                    let estimated_next_labels = conf
                                        .estimated_deadlines
                                        .iter()
                                        .map(|estimate| {
                                            let kind = if estimate.is_abstract {
                                                "abstract"
                                            } else {
                                                "paper"
                                            };
                                            format!(
                                                "Est. {}: {} · {}",
                                                if kind == "abstract" {
                                                    "Abstract"
                                                } else {
                                                    "Paper"
                                                },
                                                format_estimated_deadline_date(&estimate.deadline),
                                                conf.timezone,
                                            )
                                        })
                                        .collect::<Vec<_>>();
                                    let estimated_details = conf
                                        .estimated_deadlines
                                        .iter()
                                        .map(|estimate| {
                                            let label = if estimate.is_abstract {
                                                "Estimated Abstract Submission"
                                            } else {
                                                "Estimated Paper Submission"
                                            };
                                            (
                                                label.to_string(),
                                                format!(
                                                    "{} · {}",
                                                    format_estimated_deadline_date(
                                                        &estimate.deadline,
                                                    ),
                                                    conf.timezone,
                                                ),
                                                format!("based on {}", estimate.source_year),
                                            )
                                        })
                                        .collect::<Vec<_>>();
                                    let deadlines = detail_time_points(&conf).into_iter().map(|mut point| {
                                        point.timepoint = point.timepoint.with_timezone(&display_timezone_offset_at(
                                            &display_timezone, point.timepoint.timestamp_millis(),
                                        ));
                                        point
                                    }).collect::<Vec<_>>();
                                    let custom_base_time = base_time.get();
                                    let countdown_running = custom_base_time.is_none();
                                    let now = custom_base_time.unwrap_or_else(Utc::now);
                                    let next_index = deadlines
                                        .iter()
                                        .position(|point| point.timepoint > now);
                                    let next_remain = next_index.map(|index| {
                                        deadlines[index]
                                            .timepoint
                                            .signed_duration_since(now)
                                            .num_milliseconds()
                                            .max(0) as u64
                                    });
                                    let first_timeline_date = deadlines
                                        .first()
                                        .map(|point| {
                                            if point.timepoint > now {
                                                now.with_timezone(point.timepoint.offset())
                                                    .format("%b %-d, %Y")
                                                    .to_string()
                                            } else {
                                                point.timepoint.format("%b %-d, %Y").to_string()
                                            }
                                        });
                                    let last_timeline_date = deadlines
                                        .last()
                                        .map(|point| {
                                            if point.timepoint < now {
                                                now.with_timezone(point.timepoint.offset())
                                                    .format("%b %-d, %Y")
                                                    .to_string()
                                            } else {
                                                point.timepoint.format("%b %-d, %Y").to_string()
                                            }
                                        });
                                    let ics_filename = format!("{}-{}.ics", conf.title, conf.year);
                                    let google_calendar_open = RwSignal::new(false);
                                    let (google_calendar_links, icloud_calendar_url) =
                                        build_calendar_urls(&conf);
                                    let core_rank = conf.corerank.as_deref().unwrap_or("N");
                                    let core_label = if core_rank == "N" {
                                        "Non-CORE".to_string()
                                    } else {
                                        format!("CORE {core_rank}")
                                    };
                                    let thcpl_rank = conf.thcplrank.as_deref().unwrap_or("N");
                                    let thcpl_label = if thcpl_rank == "N" {
                                        "Non-THCPL".to_string()
                                    } else {
                                        format!("THCPL {thcpl_rank}")
                                    };
                                    let show_round = deadlines
                                        .iter()
                                        .map(|point| point.round)
                                        .max()
                                        .unwrap_or_default()
                                        > 1;
                                    let deadline_cards = deadlines
                                        .iter()
                                        .enumerate()
                                        .map(|(index, point)| {
                                            let label = deadline_detail_label(point.r#type);
                                            let label = if show_round && point.r#type != 4 {
                                                format!("Round {} {label}", point.round)
                                            } else {
                                                label.to_string()
                                            };
                                            let is_next = next_index == Some(index);
                                            let is_passed = point.timepoint <= now;
                                            let remaining = point.timepoint.signed_duration_since(now);
                                            let remaining_ms = remaining.num_milliseconds().max(0) as u64;
                                            let days = remaining.num_days();
                                            let status_class = format!(
                                                "conference-detail-deadline-status {}",
                                                urgency_class_for(remaining_ms / 1000),
                                            );
                                            let date = format!(
                                                "{} · {}",
                                                point.timepoint.format("%H:%M, %b %-d, %Y"),
                                                display_timezone,
                                            );
                                            view! {
                                                <div class=if is_next { "conference-detail-deadline is-next" } else if is_passed { "conference-detail-deadline is-passed" } else { "conference-detail-deadline" }>
                                                    <div class="conference-detail-deadline-main">
                                                        <div class="conference-detail-deadline-name">
                                                            {label}
                                                            {is_next.then(|| view! { <small>"NEXT"</small> })}
                                                        </div>
                                                        <div class="conference-detail-deadline-date">{date}</div>
                                                    </div>
                                                    <span class=status_class>
                                                        {if is_passed {
                                                            view! { "passed" }.into_any()
                                                        } else if days < 1 {
                                                            view! { <CountDown remain=remaining_ms running=countdown_running /> }.into_any()
                                                        } else if days == 1 {
                                                            view! { "1 day" }.into_any()
                                                        } else {
                                                            view! { {format!("{days} days")} }.into_any()
                                                        }}
                                                    </span>
                                                </div>
                                            }
                                        })
                                        .collect_view();
                                    view! {
                                        <DialogTitle class="conference-detail-title">
                                            <span class="conference-detail-title-text">
                                                {conf.title.clone()} " " {conf.year}
                                            </span>
                                            {
                                                let conference_key = conf.id.clone();
                                                view! {
                                                    <span
                                                        class="conference-detail-star-count"
                                                        title="GitHub user favorites"
                                                        aria-label="GitHub user favorites"
                                                    >
                                                        <Icon icon=icondata::BsStarFill />
                                                        <span>{move || favorites.count(&conference_key)}</span>
                                                    </span>
                                                }
                                            }
                                        </DialogTitle>
                                        <button
                                            type="button"
                                            class="conference-detail-close"
                                            aria-label="Close"
                                            on:click=move |_| show_conf_detail.set(false)
                                        >"×"</button>
                                        <DialogContent>
                                            <div class="conference-detail-description">
                                                <span>{conf.description.clone()}</span>
                                                <a
                                                    class="conference-detail-dblp"
                                                    href=format!(
                                                        "https://dblp.org/db/conf/{}",
                                                        conf.dblp,
                                                    )
                                                    target="_blank"
                                                    rel="noopener noreferrer"
                                                    title="View on DBLP"
                                                    aria-label="View conference on DBLP"
                                                >
                                                    <img
                                                        src="https://dblp.org/img/favicon.ico"
                                                        alt=""
                                                        aria-hidden="true"
                                                    />
                                                </a>
                                            </div>
                                            {conf.acc_str.clone().map(|rate| view! {
                                                <div class="conference-detail-acceptance">
                                                    "Acc. Rate: " {rate}
                                                </div>
                                            })}
                                            <div class="conference-detail-section">
                                                <span class="conference-detail-label">"DATES"</span>
                                                <div>{conf.date.clone()}</div>
                                            </div>
                                            <div class="conference-detail-section">
                                                <span class="conference-detail-label">"VENUE"</span>
                                                <div>{conf.place.clone()}</div>
                                            </div>
                                            {conf.comment.clone().map(|comment| view! {
                                                <div class="conference-detail-note">
                                                    "NOTE: " {comment}
                                                </div>
                                            })}
                                            <div class="conference-detail-next">
                                                <span class="conference-detail-label">"NEXT DEADLINE IN"</span>
                                                <strong>
                                                    {if let Some(remain) = next_remain {
                                                        view! { <CountDown remain detailed=true running=countdown_running /> }.into_any()
                                                    } else if is_tbd {
                                                        view! { "TBD" }.into_any()
                                                    } else {
                                                        view! { "Passed" }.into_any()
                                                    }}
                                                </strong>
                                                {estimated_next_labels
                                                    .into_iter()
                                                    .map(|label| view! {
                                                        <small class="conference-detail-next-estimate">
                                                            {label}
                                                        </small>
                                                    })
                                                    .collect_view()}
                                            </div>
                                            <div class="conference-detail-section">
                                                <span class="conference-detail-label">"IMPORTANT DEADLINES"</span>
                                                {next_remain.is_some().then(|| view! {
                                                    <div class="conference-detail-timeline">
                                                        <TimeLine
                                                            time_points=deadlines.clone()
                                                            reference_time=now
                                                            custom_reference=!countdown_running
                                                        />
                                                        <div class="conference-detail-timeline-range">
                                                            <span>{first_timeline_date.clone()}</span>
                                                            <span>{last_timeline_date.clone()}</span>
                                                        </div>
                                                    </div>
                                                })}
                                                {is_tbd.then(|| {
                                                    if estimated_details.is_empty() {
                                                        view! {
                                                            <div class="conference-detail-deadline">
                                                                "Dates to be announced"
                                                            </div>
                                                        }
                                                            .into_any()
                                                    } else {
                                                        estimated_details
                                                            .into_iter()
                                                            .map(|(label, date, source)| view! {
                                                                <div class="conference-detail-deadline is-estimated">
                                                                    <div class="conference-detail-deadline-main">
                                                                        <div class="conference-detail-deadline-name">
                                                                            {label}
                                                                            <small>"EST."</small>
                                                                        </div>
                                                                        <div class="conference-detail-deadline-date">{date}</div>
                                                                    </div>
                                                                    <span class="conference-detail-deadline-status conference-detail-estimate-source">
                                                                        {source}
                                                                    </span>
                                                                </div>
                                                            })
                                                            .collect_view()
                                                            .into_any()
                                                    }
                                                })}
                                                {deadline_cards}
                                                {(!only_submissions && conf.opening.is_none()).then(|| view! {
                                                    <div class="conference-detail-deadline">
                                                        <div class="conference-detail-deadline-main">
                                                            <div class="conference-detail-deadline-name">"Conference Opening"</div>
                                                            <div class="conference-detail-deadline-date">"TBD"</div>
                                                        </div>
                                                    </div>
                                                })}
                                            </div>
                                            <div class="conference-detail-tags">
                                                <span>{conf.displayrank.clone()}</span>
                                                <span>{core_label}</span>
                                                <span>{thcpl_label}</span>
                                                <span>{conf.subname.clone()}</span>
                                            </div>
                                            <div class="conference-detail-actions">
                                                <a class="conference-detail-website" href=conf.link.clone() target="_blank">"Visit website ↗"</a>
                                                {(!google_calendar_links.is_empty()).then(|| view! {
                                                    <button type="button" class="conference-detail-calendar-link" aria-expanded=move || google_calendar_open.get() on:click=move |_| {
                                                        google_calendar_open.update(|open| *open = !*open);
                                                    }>
                                                        <img
                                                            src="https://ssl.gstatic.com/calendar/images/dynamiclogo_2020q4/calendar_31_2x.png"
                                                            alt=""
                                                            aria-hidden="true"
                                                        />
                                                        <span>"Google Calendar"</span>
                                                    </button>
                                                })}
                                                {icloud_calendar_url.map(|url| view! {
                                                    <a class="conference-detail-calendar-link" href=url download=ics_filename.clone()>
                                                        <img
                                                            src="https://help.apple.com/assets/61526E8E1494760B754BD308/61526E8F1494760B754BD30F/zh_CN/2162f7d3de310d2b3503c0bbebdc3d56.png"
                                                            alt=""
                                                            aria-hidden="true"
                                                        />
                                                        <span>"iCloud Calendar"</span>
                                                    </a>
                                                })}
                                            </div>
                                            <Show when=move || google_calendar_open.get()>
                                                <div class="conference-detail-calendar-events">
                                                    {google_calendar_links.clone().into_iter().map(|(label, url)| view! {
                                                        <a href=url target="_blank" rel="noopener noreferrer">{label}</a>
                                                    }).collect_view()}
                                                </div>
                                            </Show>
                                        </DialogContent>
                                    }
                                })
                            }}
                        </Show>
                    </DialogBody>
                </DialogSurface>
            </Dialog>

            <div class=move || {
                if is_list_view.get() {
                    "conference-list conference-list--rows"
                } else {
                    "conference-list"
                }
            }>
                <div class="conference-list-hint">
                    {move || if use_english.get() {
                        "Click over cells for more information"
                    } else {
                        "点击卡片查看详情"
                    }}
                </div>
                <Table>
                    <TableBody>
                        {move || {
                            if paginated_list.get().is_empty() {
                                view! {
                                    <TableRow class="no-data-row">
                                        <TableCell>
                                            <div class="no-data-message">
                                                {move || {
                                                    if conferences_loading.get() {
                                                        "Loading conference deadlines..."
                                                    } else if conference_load_failed.get() {
                                                        if use_english.get() {
                                                            "Unable to load conference deadlines. Please retry."
                                                        } else {
                                                            "会议数据加载失败，请重试。"
                                                        }
                                                    } else if use_english.get() {
                                                        "No data available."
                                                    } else {
                                                        "暂无数据"
                                                    }
                                                }}
                                                <Show when=move || conference_load_failed.get()>
                                                    <button
                                                        type="button"
                                                        class="conference-load-retry"
                                                        on:click=move |_| conference_load_attempt.update(|attempt| *attempt += 1)
                                                    >
                                                        {move || if use_english.get() { "Retry" } else { "重试" }}
                                                    </button>
                                                </Show>
                                            </div>
                                        </TableCell>
                                    </TableRow>
                                }
                                    .into_any()
                            } else {
                                view! {
                                    <For
                                        each=move || paginated_list.get()
                                        key=move |conf| {
                                            (
                                                conf.id.clone(),
                                                conf.is_like,
                                                conf.status.clone(),
                                                conf.deadline.clone(),
                                                conf.deadline_type,
                                                selected_timezone.get(),
                                                base_time.get().map(|value| value.timestamp_millis()),
                                                submission_only.get(),
                                            )
                                        }
                                        children=move |conf| {
                                            let is_finished = conf.status == "FIN";
                                            let is_tbd = conf.status == "TBD";
                                            let conf_for_detail = conf.clone();
                                            let ccf_rank_value = conf.rank.clone();
                                            let ccf_rank_label = conf.displayrank.clone();
                                            let core_rank_value = conf
                                                .corerank
                                                .clone()
                                                .unwrap_or_else(|| "N".to_string());
                                            let core_tag_label = if core_rank_value == "N" {
                                                "Non-CORE".to_string()
                                            } else {
                                                format!("CORE {}", core_rank_value.clone())
                                            };
                                            let thcpl_rank_value = conf
                                                .thcplrank
                                                .clone()
                                                .unwrap_or_else(|| "N".to_string());
                                            let thcpl_tag_label = if thcpl_rank_value == "N" {
                                                "Non-THCPL".to_string()
                                            } else {
                                                format!("THCPL {}", thcpl_rank_value.clone())
                                            };
                                            let deadline_kind =
                                                deadline_summary_label(conf.deadline_type);
                                            let list_deadline_kind =
                                                deadline_short_label(conf.deadline_type);
                                            let deadline_date = conf.deadline.clone();
                                            let deadline_timezone = conf.timezone.clone();
                                            let countdown_remain = remaining_until_deadline(
                                                &deadline_date,
                                                &deadline_timezone,
                                                base_time.get_untracked().unwrap_or_else(Utc::now),
                                            )
                                            .unwrap_or(conf.remain);
                                            let countdown_running = base_time.get_untracked().is_none();
                                            let list_deadline = deadline_date.clone();
                                            let list_timezone = deadline_timezone.clone();
                                            let timezone_selection =
                                                selected_timezone.get_untracked();
                                            let list_deadline_display = format_legacy_deadline_display(
                                                &list_deadline,
                                                &list_timezone,
                                                &timezone_selection,
                                            );
                                            let list_website = conf.link.clone();
                                            let list_timeline = conf.ddls.clone();
                                            let timeline_reference = base_time
                                                .get_untracked()
                                                .unwrap_or_else(Utc::now);
                                            let next_submission = conf.next_submission.as_ref()
                                                .filter(|_| conf.status == "RUN");
                                            let next_submission_card = next_submission.map(|(kind, deadline)| {
                                                format!(
                                                    "Next submission: {} — {}",
                                                    deadline_summary_label(*kind),
                                                    format_deadline_display(deadline, &deadline_timezone),
                                                )
                                            });
                                            let next_submission_list = next_submission.map(|(kind, deadline)| {
                                                format!(
                                                    "Next submission: {} — {}",
                                                    deadline_summary_label(*kind),
                                                    format_legacy_deadline_display(
                                                        deadline,
                                                        &list_timezone,
                                                        &timezone_selection,
                                                    ),
                                                )
                                            });
                                            let estimated_deadline_display = conf
                                                .estimated_deadlines
                                                .iter()
                                                .map(|estimate| {
                                                    let kind = if estimate.is_abstract {
                                                        "abstract"
                                                    } else {
                                                        "paper"
                                                    };
                                                    let date = format_estimated_deadline_date(
                                                        &estimate.deadline,
                                                    );
                                                    (
                                                        format!(
                                                            "Est. {}: {date}",
                                                            if kind == "abstract" {
                                                                "Abstract"
                                                            } else {
                                                                "Paper"
                                                            },
                                                        ),
                                                        format!(
                                                            "Estimated from the {} deadline schedule",
                                                            estimate.source_year,
                                                        ),
                                                    )
                                                })
                                                .collect::<Vec<_>>();
                                            let estimated_deadline_card =
                                                estimated_deadline_display.clone();
                                            let estimated_deadline_list =
                                                estimated_deadline_display.clone();
                                            view! {
                                                <TableRow
                                                    on:click=move |_| {
                                                        let mut detail_conf = conf_for_detail.clone();
                                                        let rates = acceptance_rates.get_untracked();
                                                        apply_acceptance_rate(&mut detail_conf, &rates);
                                                        selected_conf.set(Some(detail_conf));
                                                        show_conf_detail.set(true);
                                                    }
                                                >
                                                    <TableCell>
                                                        <TableCellLayout>
                                                            <div class=("conf-fin", is_finished)>
                                                                <div class="conference-card-heading">
                                                                    <div class="conf-title">
                                                                        {conf.title.clone()}
                                                                        " "
                                                                        {conf.year.clone()}
                                                                    </div>
                                                                    <a
                                                                        class="conference-card-website"
                                                                        href=conf.link.clone()
                                                                        on:click=move |event| event.stop_propagation()
                                                                        target="_blank"
                                                                        aria-label="Visit conference website"
                                                                        title="Visit conference website"
                                                                    >
                                                                        <Icon icon=icondata::FiExternalLink />
                                                                    </a>
                                                                    {
                                                                        let conference_key = conf.id.clone();
                                                                        let pending_key = conference_key.clone();
                                                                        let count_key = conference_key.clone();
                                                                        let is_liked = conf.is_like;
                                                                        let label = if !favorites.loaded.get_untracked() {
                                                                            "Loading favorites"
                                                                        } else if is_liked {
                                                                            "Remove from favorites"
                                                                        } else if favorites.user.get_untracked().is_some() {
                                                                            "Add to favorites"
                                                                        } else {
                                                                            "Sign in with GitHub to favorite"
                                                                        };
                                                                        view! {
                                                                            <button
                                                                                type="button"
                                                                                class=if is_liked {
                                                                                    "conference-like-toggle is-liked"
                                                                                } else {
                                                                                    "conference-like-toggle"
                                                                                }
                                                                                disabled=move || {
                                                                                    !favorites.loaded.get()
                                                                                        || favorites.is_pending(&pending_key)
                                                                                }
                                                                                aria-label=label
                                                                                title=label
                                                                                on:click=move |event| {
                                                                                    event.stop_propagation();
                                                                                    favorites.toggle(conference_key.clone());
                                                                                }
                                                                            >
                                                                                <Icon icon=if is_liked {
                                                                                    icondata::BsStarFill
                                                                                } else {
                                                                                    icondata::BsStar
                                                                                } />
                                                                                <span class="conference-like-count">
                                                                                    {move || favorites.count(&count_key)}
                                                                                </span>
                                                                            </button>
                                                                        }
                                                                    }
                                                                </div>

                                                                <div class="conference-card-date" style="font-size: 13px; color: #606266; margin-top: 3px;">
                                                                    <div>{conf.date.clone()}</div>
                                                                    <div class="conference-card-place">{display_place(&conf.place)}</div>
                                                                    <div class="conference-list-place">{conf.place.clone()}</div>
                                                                </div>

                                                                <div class="conference-list-description">
                                                                    {conf.description.clone()}
                                                                </div>

                                                                <div class="tag-container">
                                                                    <span class=move || {
                                                                        if rank_list.get().contains(&ccf_rank_value) {
                                                                            "tag-highlight"
                                                                        } else {
                                                                            ""
                                                                        }
                                                                    }>
                                                                        <Tag class="plain-tag">
                                                                            {ccf_rank_label.clone()}
                                                                        </Tag>
                                                                    </span>
                                                                    " "
                                                                    <span class=move || {
                                                                        if core_rank_list.get().contains(&core_rank_value) {
                                                                            "tag-highlight"
                                                                        } else {
                                                                            ""
                                                                        }
                                                                    }>
                                                                        <Tag class="plain-tag">
                                                                            {core_tag_label.clone()}
                                                                        </Tag>
                                                                    </span>
                                                                    " "
                                                                    <span class=move || {
                                                                        if thcpl_rank_list.get().contains(&thcpl_rank_value) {
                                                                            "tag-highlight"
                                                                        } else {
                                                                            ""
                                                                        }
                                                                    }>
                                                                        <Tag class="plain-tag">
                                                                            {thcpl_tag_label.clone()}
                                                                        </Tag>
                                                                    </span>
                                                                    " "
                                                                    {conf.comment.clone().map(|comment| view! {
                                                                        <span class="conference-list-note">
                                                                            <b>"NOTE: "</b>{comment}
                                                                        </span>
                                                                    })}
                                                                </div>

                                                                <div class="conference-card-acceptance">
                                                                    <span class=move || {
                                                                        if check_list.get().contains(&conf.sub) {
                                                                            "conference-card-category category-highlight"
                                                                        } else {
                                                                            "conference-card-category"
                                                                        }
                                                                    }>
                                                                        {move || {
                                                                            if use_english.get() {
                                                                                conf.subname_en.clone()
                                                                            } else {
                                                                                conf.subname.clone()
                                                                            }
                                                                        }}
                                                                    </span>
                                                                </div>
                                                            </div>
                                                        </TableCellLayout>
                                                    </TableCell>

                                                    <TableCell>
                                                        <TableCellLayout>

                                                            <div class=(
                                                                "conf-fin",
                                                                is_finished,
                                                            )>
                                                                {if is_finished {
                                                                    view! {
                                                                        <div class="conference-card-passed">
                                                                            "Deadline passed"
                                                                        </div>
                                                                    }
                                                                        .into_any()
                                                                } else {
                                                                    view! {
                                                                        <div class="conference-card-deadline-row">
                                                                            {if is_tbd {
                                                                                view! {
                                                                                    <div class="countdown-container">
                                                                                        <div class="countdown-display">
                                                                                            <span class="countdown-value">"TBD"</span>
                                                                                        </div>
                                                                                    </div>
                                                                                }
                                                                                    .into_any()
                                                                            } else {
                                                                                view! {
                                                                                    <div class="countdown-container">
                                                                                        <div class="countdown-display">
                                                                                            <span class="countdown-value">
                                                                                                {move || {
                                                                                                    if is_list_view.get() {
                                                                                                        view! {
                                                                                                            <CountDown remain=countdown_remain legacy=true running=countdown_running />
                                                                                                        }
                                                                                                            .into_any()
                                                                                                    } else {
                                                                                                        view! {
                                                                                                            <CountDown remain=countdown_remain running=countdown_running />
                                                                                                        }
                                                                                                            .into_any()
                                                                                                    }
                                                                                                }}
                                                                                                {move || {
                                                                                                    if is_list_view.get() {
                                                                                                        view! {
                                                                                                            <span class="conference-list-calendar" aria-hidden="true">
                                                                                                                <Icon icon=icondata::VsCalendar />
                                                                                                            </span>
                                                                                                        }
                                                                                                            .into_any()
                                                                                                    } else {
                                                                                                        view! {}.into_any()
                                                                                                    }
                                                                                                }}
                                                                                            </span>
                                                                                        </div>
                                                                                    </div>
                                                                                }
                                                                                    .into_any()
                                                                            }}
                                                                            <div class="conference-card-deadline" style="font-size: 11px; color: #606266; margin-top: 3px;">
                                                                                {if is_tbd {
                                                                                    if estimated_deadline_card.is_empty() {
                                                                                        view! {
                                                                                            <span>
                                                                                                <a
                                                                                                    href="https://github.com/ccfddl/ccf-deadlines/pulls"
                                                                                                    on:click=move |event| event.stop_propagation()
                                                                                                    target="_blank"
                                                                                                >
                                                                                                    "pull request to update"
                                                                                                </a>
                                                                                            </span>
                                                                                        }
                                                                                            .into_any()
                                                                                    } else {
                                                                                        view! {
                                                                                            <span>
                                                                                                {estimated_deadline_card
                                                                                                    .into_iter()
                                                                                                    .map(|(label, title)| view! {
                                                                                                        <span class="conference-card-estimate" title=title>
                                                                                                            {label}
                                                                                                        </span>
                                                                                                    })
                                                                                                    .collect_view()}
                                                                                            </span>
                                                                                        }
                                                                                            .into_any()
                                                                                    }
                                                                                } else {
                                                                                    view! {
                                                                                        <span>
                                                                                            <b>{deadline_kind}</b>
                                                                                            <small>{format_deadline_display(
                                                                                                &deadline_date,
                                                                                                &deadline_timezone,
                                                                                            )}</small>
                                                                                            {next_submission_card.map(|label| view! {
                                                                                                <b class="conference-card-next-submission">{label}</b>
                                                                                            })}
                                                                                        </span>
                                                                                    }
                                                                                        .into_any()
                                                                                }}
                                                                            </div>
                                                                        </div>
                                                                    }
                                                                        .into_any()
                                                                }}
                                                                {move || {
                                                                    if is_list_view.get() {
                                                                        let timeline = if is_finished || is_tbd {
                                                                            view! {}.into_any()
                                                                        } else {
                                                                            view! {
                                                                                <TimeLine
                                                                                    time_points=list_timeline.clone()
                                                                                    reference_time=timeline_reference
                                                                                    custom_reference=!countdown_running
                                                                                />
                                                                            }
                                                                                .into_any()
                                                                        };
                                                                        view! {
                                                                            <div class="conference-list-deadline-meta">
                                                                                {if is_tbd {
                                                                                    if estimated_deadline_list.is_empty() {
                                                                                        view! {
                                                                                            <span>
                                                                                                <a
                                                                                                    href="https://github.com/ccfddl/ccf-deadlines/pulls"
                                                                                                    on:click=move |event| event.stop_propagation()
                                                                                                    target="_blank"
                                                                                                >
                                                                                                    "pull request to update"
                                                                                                </a>
                                                                                            </span>
                                                                                        }
                                                                                            .into_any()
                                                                                    } else {
                                                                                        view! {
                                                                                            <span>
                                                                                                {estimated_deadline_list
                                                                                                    .clone()
                                                                                                    .into_iter()
                                                                                                    .map(|(label, title)| view! {
                                                                                                        <span class="conference-card-estimate" title=title>
                                                                                                            {label}
                                                                                                        </span>
                                                                                                    })
                                                                                                    .collect_view()}
                                                                                            </span>
                                                                                        }
                                                                                            .into_any()
                                                                                    }
                                                                                } else {
                                                                                    view! {
                                                                                        <span>
                                                                                            {list_deadline_kind}": "
                                                                                            {list_deadline_display.clone()}
                                                                                        </span>
                                                                                        {next_submission_list.clone().map(|label| view! { <div>{label}</div> })}
                                                                                    }
                                                                                        .into_any()
                                                                                }}
                                                                            </div>
                                                                            <div class="conference-list-website">
                                                                                "Website: "
                                                                                <a
                                                                                    href=list_website.clone()
                                                                                    on:click=move |event| event.stop_propagation()
                                                                                    target="_blank"
                                                                                >
                                                                                    {list_website.clone()}
                                                                                </a>
                                                                            </div>
                                                                            {timeline}
                                                                        }
                                                                            .into_any()
                                                                    } else {
                                                                        view! {}.into_any()
                                                                    }
                                                                }}
                                                            </div>
                                                        </TableCellLayout>
                                                    </TableCell>
                                                </TableRow>
                                            }
                                        }
                                    />
                                }
                                    .into_any()
                            }
                        }}
                    </TableBody>
                </Table>
            </div>

            <div class="footer">
                <div class="footer-text">
                    <SiteFooterLinks use_english />
                    <span class="footer-credit" data-nosnippet="">
                        "Maintained by @ccfddl. If you find it useful, star or follow "
                        <a style="color: #666666" href="https://github.com/ccfddl" target="_blank">
                            "@ccfddl"
                        </a> " on Github."
                    </span>
                </div>
                <div class="footer-pagination">
                    <Pagination page page_count />
                </div>
            </div>

            <style>
                {r#"
                .tag-container .tag-highlight .plain-tag {
                                    background: #e9f2fa !important;
                                    color: #356d9e !important;
                                    border: 1px solid #b8d2e8 !important;
                  font-weight: 600;
                }
                "#}
            </style>
        </section>
    }
}

static UTC_MAP: OnceLock<HashMap<String, String>> = OnceLock::new();
type AcceptanceRateMap = HashMap<String, Vec<(i32, String)>>;

fn browser_origin() -> Option<String> {
    window().and_then(|browser| browser.location().origin().ok())
}

const DISPLAY_TIMEZONES: &[&str] = &[
    "UTC",
    "Pacific/Honolulu",
    "America/Los_Angeles",
    "America/Denver",
    "America/Chicago",
    "America/New_York",
    "America/Sao_Paulo",
    "Europe/London",
    "Europe/Paris",
    "Europe/Berlin",
    "Africa/Cairo",
    "Asia/Dubai",
    "Asia/Kolkata",
    "Asia/Bangkok",
    "Asia/Shanghai",
    "Asia/Tokyo",
    "Australia/Sydney",
    "Pacific/Auckland",
];

#[cfg(target_arch = "wasm32")]
pub(crate) fn display_timezone_options(browser_timezone: &str) -> Vec<String> {
    use wasm_bindgen::JsCast;
    use web_sys::js_sys::Array;

    let mut options =
        web_sys::js_sys::eval("Intl.supportedValuesOf ? Intl.supportedValuesOf('timeZone') : []")
            .ok()
            .and_then(|value| value.dyn_into::<Array>().ok())
            .filter(|values| values.length() > 0)
            .map(|values| {
                values
                    .iter()
                    .filter_map(|value| value.as_string())
                    .collect()
            })
            .unwrap_or_else(|| fallback_display_timezone_options());
    if !options.iter().any(|timezone| timezone == "UTC") {
        options.insert(0, "UTC".to_string());
    }
    options.retain(|timezone| timezone != browser_timezone);
    options.insert(0, browser_timezone.to_string());
    options
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn display_timezone_options(browser_timezone: &str) -> Vec<String> {
    let mut options = fallback_display_timezone_options();
    options.retain(|timezone| timezone != browser_timezone);
    options.insert(0, browser_timezone.to_string());
    options
}

fn fallback_display_timezone_options() -> Vec<String> {
    DISPLAY_TIMEZONES
        .iter()
        .map(|timezone| (*timezone).to_string())
        .collect()
}

pub(crate) fn is_supported_display_timezone(value: &str, browser_timezone: &str) -> bool {
    display_timezone_options(browser_timezone)
        .iter()
        .any(|timezone| timezone == value)
}

pub(crate) fn display_timezone_label_at(timezone: &str, timestamp_millis: i64) -> String {
    #[cfg(target_arch = "wasm32")]
    let Some(offset) = timezone_offset_from_intl(timezone, timestamp_millis) else {
        return timezone.to_string();
    };
    #[cfg(not(target_arch = "wasm32"))]
    let offset = display_timezone_offset_at(timezone, timestamp_millis);
    let offset_minutes = offset.local_minus_utc() / 60;
    let sign = if offset_minutes < 0 { '-' } else { '+' };
    let minutes = offset_minutes.unsigned_abs();
    let hours = minutes / 60;
    let remainder = minutes % 60;
    let offset = if remainder == 0 {
        format!("UTC{sign}{hours}")
    } else {
        format!("UTC{sign}{hours}:{remainder:02}")
    };
    format!("{timezone} ({offset})")
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn display_timezone_offset_at(timezone: &str, timestamp_millis: i64) -> FixedOffset {
    timezone_offset_from_intl(timezone, timestamp_millis)
        .unwrap_or_else(|| FixedOffset::east_opt(0).expect("UTC offset is valid"))
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn timezone_offset_from_intl(
    timezone: &str,
    timestamp_millis: i64,
) -> Option<FixedOffset> {
    use wasm_bindgen::JsCast;
    use web_sys::js_sys::{Array, Date, Function, Intl, Object, Reflect};

    let locales = Array::new();
    locales.push(&"en-US".into());
    let options = Object::new();
    for (key, value) in [
        ("timeZone", timezone),
        ("year", "numeric"),
        ("month", "2-digit"),
        ("day", "2-digit"),
        ("hour", "2-digit"),
        ("minute", "2-digit"),
        ("second", "2-digit"),
        ("hourCycle", "h23"),
    ] {
        Reflect::set(&options, &key.into(), &value.into()).ok()?;
    }

    let intl = Reflect::get(&web_sys::js_sys::global(), &"Intl".into()).ok()?;
    let constructor = Reflect::get(&intl, &"DateTimeFormat".into())
        .ok()?
        .dyn_into::<Function>()
        .ok()?;
    let arguments = Array::new();
    arguments.push(&locales);
    arguments.push(&options);
    let formatter = Reflect::construct(&constructor, &arguments)
        .ok()?
        .dyn_into::<Intl::DateTimeFormat>()
        .ok()?;
    let date = Date::new(&wasm_bindgen::JsValue::from_f64(timestamp_millis as f64));
    let parts = formatter.format_to_parts(&date);
    let mut values = HashMap::new();
    for part in parts.iter() {
        let kind = Reflect::get(&part, &"type".into()).ok()?.as_string()?;
        let value = Reflect::get(&part, &"value".into()).ok()?.as_string()?;
        values.insert(kind, value);
    }

    let number = |name: &str| values.get(name)?.parse::<u32>().ok();
    let local_time =
        NaiveDate::from_ymd_opt(number("year")? as i32, number("month")?, number("day")?)?
            .and_hms_opt(number("hour")?, number("minute")?, number("second")?)?;
    let instant_millis = timestamp_millis.div_euclid(1000) * 1000;
    let offset_minutes =
        (local_time.and_utc().timestamp_millis() - instant_millis).div_euclid(60_000);
    FixedOffset::east_opt((offset_minutes * 60) as i32)
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn display_timezone_offset_at(timezone: &str, _timestamp_millis: i64) -> FixedOffset {
    let seconds = match timezone {
        "Pacific/Honolulu" => -10 * 3600,
        "America/Los_Angeles" => -8 * 3600,
        "America/Denver" => -7 * 3600,
        "America/Chicago" => -6 * 3600,
        "America/New_York" => -5 * 3600,
        "America/Sao_Paulo" => -3 * 3600,
        "Europe/Paris" | "Europe/Berlin" | "Africa/Cairo" => 3600,
        "Asia/Dubai" => 4 * 3600,
        "Asia/Kolkata" => 5 * 3600 + 1800,
        "Asia/Bangkok" => 7 * 3600,
        "Asia/Shanghai" => 8 * 3600,
        "Asia/Tokyo" => 9 * 3600,
        "Australia/Sydney" => 10 * 3600,
        "Pacific/Auckland" => 12 * 3600,
        _ => 0,
    };
    FixedOffset::east_opt(seconds).expect("display timezone offset is valid")
}

fn build_conf_items(
    conferences: Vec<Conference>,
    categories: &[Category],
    likes: &HashSet<String>,
    acceptance_rates: &AcceptanceRateMap,
    display_timezone: &str,
    reference_time: DateTime<Utc>,
    submission_only: bool,
) -> Vec<ConfItem> {
    let current_time = reference_time.fixed_offset();
    let mut items = Vec::new();

    for conference in conferences {
        for edition in &conference.confs {
            let Some(last_timeline) = edition.timeline.last() else {
                continue;
            };
            let mut deadline = last_timeline.deadline.clone();
            let mut deadline_type = 1;
            let mut abstract_deadline = None;
            let mut comment = last_timeline.comment.clone();
            let mut deadlines = Vec::<TimePoint>::new();
            let mut upcoming_deadlines = Vec::new();
            let mut latest_deadline = None;

            for (round_index, timeline_item) in edition.timeline.iter().enumerate() {
                let timeline_deadlines = [
                    (0, timeline_item.abstract_deadline.as_deref()),
                    (1, Some(timeline_item.deadline.as_str())),
                    (2, timeline_item.rebuttal_deadline.as_deref()),
                    (3, timeline_item.decision_deadline.as_deref()),
                ];

                for (kind, raw_deadline) in timeline_deadlines {
                    if submission_only && kind > 1 {
                        continue;
                    }
                    let Some(raw_deadline) = raw_deadline else {
                        continue;
                    };
                    let Some(value) = parse_deadline_to_rfc3339(raw_deadline, &edition.timezone)
                        .and_then(|value| DateTime::parse_from_rfc3339(&value).ok())
                    else {
                        continue;
                    };
                    let display_offset =
                        display_timezone_offset_at(display_timezone, value.timestamp_millis());
                    deadlines.push(TimePoint {
                        timepoint: value.with_timezone(&display_offset),
                        r#type: kind,
                        round: round_index + 1,
                        comment: timeline_item.comment.clone(),
                    });

                    let candidate = (
                        value,
                        raw_deadline.to_string(),
                        kind,
                        timeline_item.comment.clone(),
                    );
                    if latest_deadline.as_ref().is_none_or(
                        |latest: &(DateTime<FixedOffset>, String, i32, Option<String>)| {
                            candidate.0 > latest.0
                        },
                    ) {
                        latest_deadline = Some(candidate.clone());
                    }
                    if value > current_time {
                        upcoming_deadlines.push(candidate);
                    }
                }
            }

            deadlines.sort_by_key(|point| point.timepoint);

            let has_upcoming_deadline = !upcoming_deadlines.is_empty();
            let selected_deadline = upcoming_deadlines
                .iter()
                .min_by(|left, right| left.0.cmp(&right.0))
                .or(latest_deadline.as_ref());
            if let Some((_, next_deadline, next_type, next_comment)) = selected_deadline {
                deadline = next_deadline.clone();
                deadline_type = *next_type;
                abstract_deadline = (*next_type == 0).then(|| next_deadline.clone());
                comment = next_comment.clone();
            }
            let next_submission = if deadline_type > 1 {
                upcoming_deadlines
                    .into_iter()
                    .filter(|(_, _, kind, comment)| {
                        *kind <= 1 && !is_commitment_round(comment.as_deref())
                    })
                    .min_by_key(|(instant, _, _, _)| *instant)
                    .map(|(_, deadline, kind, _)| (kind, deadline))
            } else {
                None
            };

            let category = categories
                .iter()
                .find(|category| category.sub == conference.sub);
            let display_rank = RANK_OPTIONS
                .iter()
                .find(|(rank, _)| *rank == conference.rank.ccf)
                .map(|(_, label)| *label)
                .unwrap_or("Non-CCF")
                .to_string();
            let opening = edition
                .opening
                .as_deref()
                .and_then(|raw| parse_deadline_to_rfc3339(raw, &edition.timezone))
                .and_then(|value| DateTime::parse_from_rfc3339(&value).ok())
                .map(|value| TimePoint {
                    timepoint: value.with_timezone(&display_timezone_offset_at(
                        display_timezone,
                        value.timestamp_millis(),
                    )),
                    r#type: 4,
                    round: 0,
                    comment: None,
                });
            let mut item = ConfItem {
                conference_key: conference.conference_key.clone(),
                title: conference.title.clone(),
                description: conference.description.clone(),
                sub: conference.sub.clone(),
                rank: conference.rank.ccf.clone(),
                corerank: conference.rank.core.clone(),
                thcplrank: conference.rank.thcpl.clone(),
                displayrank: display_rank,
                dblp: conference.dblp.clone(),
                year: edition.year,
                id: edition.id.clone(),
                link: edition.link.clone(),
                abstract_deadline,
                deadline,
                deadline_type,
                next_submission,
                comment,
                timezone: edition.timezone.clone(),
                date: edition.date.clone(),
                place: edition.place.clone(),
                status: String::new(),
                is_like: likes.contains(&edition.id),
                remain: 0,
                subname: category.map(|value| value.name.clone()).unwrap_or_default(),
                subname_en: category
                    .map(|value| value.name_en.clone())
                    .unwrap_or_default(),
                acc_str: recent_acceptance_rates(
                    conference.conference_key.as_deref(),
                    &conference.sub,
                    &conference.title,
                    edition.year,
                    acceptance_rates,
                ),
                ddls: deadlines,
                opening: if submission_only {
                    None
                } else {
                    opening.clone()
                },
                estimated_deadlines: Vec::new(),
            };

            // FIN describes the selected deadline scope. The original edition data
            // stays intact, so switching back restores all milestones and opening.
            if submission_only {
                if opening
                    .as_ref()
                    .is_some_and(|point| point.timepoint <= current_time)
                {
                    item.status = "FIN".to_string();
                    items.push(item);
                    continue;
                }
                // A later round with an unpublished paper deadline must remain TBD
                // after known submissions pass, rather than disappearing as FIN.
                if !has_upcoming_deadline
                    && edition.timeline.iter().any(|round| round.deadline == "TBD")
                {
                    item.deadline = "TBD".to_string();
                    item.deadline_type = 1;
                    item.abstract_deadline = None;
                }
            }

            if item.deadline == "TBD" {
                let finished = opening
                    .as_ref()
                    .map_or(edition.year < current_time.year(), |opening| {
                        opening.timepoint <= current_time
                    });
                if finished {
                    // Missing historical clock precision does not make an old edition upcoming.
                    item.status = "FIN".to_string();
                } else {
                    item.status = "TBD".to_string();
                    item.estimated_deadlines = estimate_deadlines(&conference, edition);
                }
                items.push(item);
                continue;
            }

            if let Some(deadline_time) = parse_deadline_to_rfc3339(&item.deadline, &item.timezone)
                .and_then(|value| DateTime::parse_from_rfc3339(&value).ok())
            {
                let remaining = deadline_time.signed_duration_since(current_time);
                let opening = item.opening.as_ref();
                if opening.is_some_and(|point| point.timepoint <= current_time) {
                    item.status = "FIN".to_string();
                } else if remaining.num_milliseconds() <= 0 {
                    if let Some(opening) = opening {
                        item.status = "RUN".to_string();
                        item.remain = opening
                            .timepoint
                            .signed_duration_since(current_time)
                            .num_milliseconds() as u64;
                        item.deadline = edition
                            .opening
                            .clone()
                            .expect("parsed opening has a source date");
                        item.deadline_type = 4;
                        item.abstract_deadline = None;
                        item.comment = None;
                    } else {
                        item.status = "FIN".to_string();
                    }
                } else {
                    item.remain = remaining.num_milliseconds() as u64;
                    item.status = "RUN".to_string();
                }
            }
            items.push(item);
        }
    }

    items
}

fn is_commitment_round(comment: Option<&str>) -> bool {
    comment
        .and_then(|comment| comment.split(';').next())
        .is_some_and(|label| label.to_ascii_lowercase().contains("commitment"))
}

fn favorite_sort_group(status: &str, is_like: bool) -> u8 {
    match (status == "FIN", is_like) {
        (false, true) => 0,
        (false, false) => 1,
        (true, _) => 2,
    }
}

fn star_count_sort_key(status: &str, count: u64) -> (bool, Reverse<u64>) {
    (status == "FIN", Reverse(count))
}

fn estimate_deadlines(conference: &Conference, edition: &ConferenceYear) -> Vec<EstimatedDeadline> {
    let Some(previous) = conference
        .confs
        .iter()
        .find(|candidate| candidate.year == edition.year - 1)
    else {
        return Vec::new();
    };

    let abstract_deadline = previous
        .timeline
        .iter()
        .filter_map(|timeline| timeline.abstract_deadline.as_deref())
        .filter(|deadline| *deadline != "TBD")
        .filter_map(shift_deadline_one_year)
        .min()
        .map(|deadline| EstimatedDeadline {
            deadline,
            is_abstract: true,
            source_year: previous.year,
        });
    let paper_deadline = previous
        .timeline
        .iter()
        .map(|timeline| timeline.deadline.as_str())
        .filter(|deadline| *deadline != "TBD")
        .filter_map(shift_deadline_one_year)
        .min()
        .map(|deadline| EstimatedDeadline {
            deadline,
            is_abstract: false,
            source_year: previous.year,
        });

    [abstract_deadline, paper_deadline]
        .into_iter()
        .flatten()
        .collect()
}

fn shift_deadline_one_year(deadline: &str) -> Option<String> {
    let (date_value, time_value) = deadline
        .split_once(' ')
        .map_or((deadline, None), |(date, time)| (date, Some(time)));
    let date = NaiveDate::parse_from_str(date_value, "%Y-%m-%d").ok()?;
    let next_year = date.year() + 1;
    let shifted = date
        .with_year(next_year)
        .or_else(|| date.with_day(28)?.with_year(next_year))?;

    Some(match time_value {
        Some(time) => format!("{} {time}", shifted.format("%Y-%m-%d")),
        None => shifted.format("%Y-%m-%d").to_string(),
    })
}

fn acceptance_lookup_key(key: Option<&str>, category: &str, title: &str) -> String {
    key.map(str::to_owned)
        .unwrap_or_else(|| format!("legacy:{category}:{title}"))
}

fn build_acceptance_rate_map(
    all_acc: Vec<ConfAccRate>,
    conferences: &[Conference],
) -> AcceptanceRateMap {
    let mut rates = AcceptanceRateMap::new();
    let mut title_counts = HashMap::<String, usize>::new();
    for acceptance in &all_acc {
        *title_counts.entry(acceptance.title.clone()).or_default() += 1;
    }
    for acceptance in all_acc {
        let key = if let Some(key) = &acceptance.conference_key {
            key.clone()
        } else {
            // Old cached payloads lack source identities. Never guess if either
            // the payload or the complete conference catalog has a title collision.
            let candidates = conferences
                .iter()
                .filter(|conference| conference.title == acceptance.title)
                .collect::<Vec<_>>();
            if title_counts.get(&acceptance.title) != Some(&1) || candidates.len() != 1 {
                continue;
            }
            let conference = candidates[0];
            acceptance_lookup_key(
                conference.conference_key.as_deref(),
                &conference.sub,
                &conference.title,
            )
        };
        let mut conference_rates = acceptance.accept_rates
            .into_iter()
            .map(|rate| (rate.year, rate.label))
            .collect::<Vec<_>>();
        conference_rates.sort_by(|left, right| right.0.cmp(&left.0));
        conference_rates.dedup_by(|left, right| left.0 == right.0);

        // A cached conference catalog can predate the key field while the rates
        // are fresh. A category-qualified alias keeps it usable without mixing
        // conferences with the same title in different categories.
        if let Some((category, _)) = key.split_once('/') {
            let candidates = conferences
                .iter()
                .filter(|conference| {
                    conference.conference_key.is_none()
                        && conference.sub == category
                        && conference.title == acceptance.title
                })
                .collect::<Vec<_>>();
            if candidates.len() == 1 {
                rates.insert(
                    acceptance_lookup_key(None, category, &acceptance.title),
                    conference_rates.clone(),
                );
            }
        }
        rates.insert(key, conference_rates);
    }
    rates
}

fn apply_acceptance_rate(item: &mut ConfItem, rates: &AcceptanceRateMap) {
    item.acc_str = recent_acceptance_rates(
        item.conference_key.as_deref(), &item.sub, &item.title, item.year, rates,
    );
}

fn recent_acceptance_rates(
    conference_key: Option<&str>,
    category: &str,
    conference_title: &str,
    conference_year: i32,
    rates: &AcceptanceRateMap,
) -> Option<String> {
    let key = acceptance_lookup_key(conference_key, category, conference_title);
    let recent_rates = rates
        .get(&key)?
        .iter()
        .filter(|(year, _)| *year <= conference_year)
        .take(2)
        .map(|(_, label)| label.as_str())
        .collect::<Vec<_>>();

    (!recent_rates.is_empty()).then(|| recent_rates.join("  ·  "))
}

fn detail_time_points(conf: &ConfItem) -> Vec<TimePoint> {
    let mut points = conf.ddls.clone();
    points.extend(conf.opening.clone());
    points.sort_by_key(|point| point.timepoint);
    points
}

fn build_calendar_urls(conf: &ConfItem) -> (Vec<(String, String)>, Option<String>) {
    let deadlines = detail_time_points(conf);
    if deadlines.is_empty() {
        return (Vec::new(), None);
    }
    let multiple_rounds = deadlines.iter().any(|point| point.round > 1);
    let google = deadlines.iter().map(|point| {
        let label = deadline_detail_label(point.r#type);
        let label = if multiple_rounds && point.r#type != 4 {
            format!("Round {} {label}", point.round)
        } else {
            label.to_string()
        };
        let start = point.timepoint.with_timezone(&Utc);
        let end = start + Duration::minutes(1);
        let title = format!("{} {} {label}", conf.title, conf.year);
        let url = format!(
            "https://calendar.google.com/calendar/render?action=TEMPLATE&text={}&dates={}/{}&details={}&location={}",
            encode(&title),
            start.format("%Y%m%dT%H%M%SZ"),
            end.format("%Y%m%dT%H%M%SZ"),
            encode(&calendar_event_description(conf, point)),
            encode(&conf.place),
        );
        (label, url)
    }).collect();
    let icloud = format!(
        "data:text/calendar;charset=utf-8,{}",
        encode(&build_conference_ical(conf))
    );
    (google, Some(icloud))
}

fn calendar_event_description(conf: &ConfItem, point: &TimePoint) -> String {
    [
        point.comment.as_deref(),
        Some(conf.description.as_str()),
        Some(conf.link.as_str()),
    ]
    .into_iter()
    .flatten()
    .filter(|part| !part.trim().is_empty())
    .collect::<Vec<_>>()
    .join("\n")
}

fn build_conference_ical(conf: &ConfItem) -> String {
    let mut lines = vec![
        "BEGIN:VCALENDAR".to_string(),
        "VERSION:2.0".to_string(),
        "PRODID:-//CCFDDL//Conference Deadlines//EN".to_string(),
        "CALSCALE:GREGORIAN".to_string(),
    ];
    let timestamp = Utc::now().format("%Y%m%dT%H%M%SZ").to_string();
    let multiple_rounds = conf.ddls.iter().any(|point| point.round > 1);

    for point in &detail_time_points(conf) {
        let start = point.timepoint.with_timezone(&Utc);
        let end = start + Duration::minutes(1);
        let label = deadline_detail_label(point.r#type);
        let label = if multiple_rounds && point.r#type != 4 {
            format!("Round {} {label}", point.round)
        } else {
            label.to_string()
        };
        lines.extend([
            "BEGIN:VEVENT".to_string(),
            format!(
                "UID:{}-{}-{}@ccfddl.com",
                conf.id, point.round, point.r#type
            ),
            format!("DTSTAMP:{timestamp}"),
            format!("DTSTART:{}", start.format("%Y%m%dT%H%M%SZ")),
            format!("DTEND:{}", end.format("%Y%m%dT%H%M%SZ")),
            format!(
                "SUMMARY:{}",
                escape_ical_text(&format!("{} {} {label}", conf.title, conf.year))
            ),
            format!(
                "DESCRIPTION:{}",
                escape_ical_text(&calendar_event_description(conf, point))
            ),
            format!("LOCATION:{}", escape_ical_text(&conf.place)),
            "END:VEVENT".to_string(),
        ]);
    }
    lines.push("END:VCALENDAR".to_string());
    lines.iter().map(|line| fold_ical_line(line)).collect()
}

fn escape_ical_text(text: &str) -> String {
    text.replace("\r\n", "\n")
        .replace('\r', "\n")
        .replace('\\', "\\\\")
        .replace('\n', "\\n")
        .replace(',', "\\,")
        .replace(';', "\\;")
}

fn fold_ical_line(line: &str) -> String {
    let mut folded = String::new();
    let mut octets = 0;
    for character in line.chars() {
        let width = character.len_utf8();
        if octets + width > 75 {
            folded.push_str("\r\n ");
            octets = 1;
        }
        folded.push(character);
        octets += width;
    }
    folded.push_str("\r\n");
    folded
}

fn normalize_timezone(tz: &str) -> String {
    match tz {
        "AoE" => "UTC-12".to_string(),
        "UTC" => "UTC+0".to_string(),
        _ => tz.to_string(),
    }
}

fn display_place(place: &str) -> String {
    if place.chars().count() <= 28 {
        return place.to_string();
    }

    place
        .split(',')
        .last()
        .map(str::trim)
        .filter(|segment| !segment.is_empty())
        .unwrap_or(place)
        .to_string()
}

pub(crate) fn format_datetime_local(time: DateTime<Utc>, timezone: &str) -> String {
    let offset = display_timezone_offset_at(timezone, time.timestamp_millis());
    time.with_timezone(&offset)
        .format("%Y-%m-%dT%H:%M:%S")
        .to_string()
}

fn parse_datetime_local(value: &str, timezone: &str) -> Option<DateTime<Utc>> {
    let local_time = chrono::NaiveDateTime::parse_from_str(value, "%Y-%m-%dT%H:%M:%S")
        .or_else(|_| chrono::NaiveDateTime::parse_from_str(value, "%Y-%m-%dT%H:%M"))
        .ok()?;
    let tentative_utc = local_time.and_utc();
    let offset = display_timezone_offset_at(timezone, tentative_utc.timestamp_millis());
    Some(tentative_utc - Duration::seconds(offset.local_minus_utc().into()))
}

pub(crate) fn format_base_time_display(value: &str) -> String {
    let mut display = value.replace('-', "/").replace('T', " ");
    if display.matches(':').count() == 1 {
        display.push_str(":00");
    }
    display
}

fn remaining_until_deadline(
    deadline: &str,
    timezone: &str,
    reference_time: DateTime<Utc>,
) -> Option<u64> {
    let deadline_time = parse_deadline_to_rfc3339(deadline, timezone)
        .and_then(|value| DateTime::parse_from_rfc3339(&value).ok())?;
    Some(
        deadline_time
            .signed_duration_since(reference_time)
            .num_milliseconds()
            .max(0) as u64,
    )
}

fn deadline_summary_label(deadline_type: i32) -> &'static str {
    match deadline_type {
        0 => "Abstract Submission",
        2 => "Rebuttal Submission",
        3 => "Final Decisions",
        4 => "Conference Opening",
        _ => "Paper Submission",
    }
}

fn deadline_short_label(deadline_type: i32) -> &'static str {
    match deadline_type {
        0 => "Abstract Deadline",
        2 => "Rebuttal Submission",
        3 => "Final Decisions",
        4 => "Conference Opening",
        _ => "Paper Deadline",
    }
}

fn deadline_detail_label(deadline_type: i32) -> &'static str {
    match deadline_type {
        0 => "Abstract Submission",
        2 => "Rebuttal Submission",
        3 => "Final Decisions",
        4 => "Conference Opening",
        _ => "Paper Submission",
    }
}

fn format_estimated_deadline_date(deadline: &str) -> String {
    deadline
        .split_whitespace()
        .next()
        .and_then(|date| NaiveDate::parse_from_str(date, "%Y-%m-%d").ok())
        .map(|date| date.format("%b %-d, %Y").to_string())
        .unwrap_or_else(|| deadline.to_string())
}

fn format_deadline_display(deadline: &str, timezone: &str) -> String {
    parse_deadline_to_rfc3339(deadline, timezone)
        .and_then(|value| DateTime::parse_from_rfc3339(&value).ok())
        .map(|value| format!("{} ({})", value.format("%H:%M, %b %-d, %Y"), timezone))
        .unwrap_or_else(|| format!("{} ({})", deadline, timezone))
}

fn format_legacy_deadline_display(
    deadline: &str,
    timezone: &str,
    display_timezone: &str,
) -> String {
    let Some(origin_time) = parse_deadline_to_rfc3339(deadline, timezone)
        .and_then(|value| DateTime::parse_from_rfc3339(&value).ok())
    else {
        return format!("{} ({})", deadline, normalize_timezone(timezone));
    };

    let selected_offset =
        display_timezone_offset_at(display_timezone, origin_time.timestamp_millis());
    let local_time = origin_time.with_timezone(&selected_offset);
    let day = local_time.day();
    let suffix = match day % 100 {
        11..=13 => "th",
        _ => match day % 10 {
            1 => "st",
            2 => "nd",
            3 => "rd",
            _ => "th",
        },
    };
    let local_timezone = match display_timezone {
        "Asia/Shanghai" | "Asia/Chongqing" => "CST".to_string(),
        "UTC" | "Etc/UTC" | "Etc/GMT" => "UTC".to_string(),
        "" => format_utc_offset(selected_offset.local_minus_utc()),
        value => value.to_string(),
    };

    format!(
        "{} {} {}{} {} {} {} ({} {})",
        local_time.format("%a"),
        local_time.format("%b"),
        day,
        suffix,
        local_time.year(),
        local_time.format("%H:%M:%S"),
        local_timezone,
        origin_time.format("%Y-%m-%d %H:%M:%S"),
        normalize_timezone(timezone),
    )
}

fn format_utc_offset(offset_seconds: i32) -> String {
    let sign = if offset_seconds >= 0 { '+' } else { '-' };
    let total_minutes = offset_seconds.unsigned_abs() / 60;
    let hours = total_minutes / 60;
    let minutes = total_minutes % 60;
    if minutes == 0 {
        format!("UTC{sign}{hours}")
    } else {
        format!("UTC{sign}{hours}:{minutes:02}")
    }
}

/// Nth (1-indexed) Sunday of the given month/year.
fn nth_sunday(year: i32, month: u32, n: u32) -> Option<NaiveDate> {
    let first = NaiveDate::from_ymd_opt(year, month, 1)?;
    let days_to_first_sunday = (7 - first.weekday().num_days_from_sunday()) % 7;
    Some(first + Duration::days(days_to_first_sunday as i64 + 7 * (n as i64 - 1)))
}

/// Whether the given date falls within US daylight saving time, which runs from
/// the second Sunday in March to the first Sunday in November.
fn is_us_dst(date: NaiveDate) -> bool {
    let year = date.year();
    match (nth_sunday(year, 3, 2), nth_sunday(year, 11, 1)) {
        (Some(start), Some(end)) => date >= start && date < end,
        _ => false,
    }
}

/// Resolve a timezone label to a fixed `+HH:MM` / `-HH:MM` offset for a given
/// deadline date. Labels with a constant offset (`UTC-8`, `AoE`, ...) ignore the
/// date; daylight-saving labels such as `PT` (US Pacific Time) pick UTC-7 during
/// DST and UTC-8 otherwise based on the deadline date.
fn resolve_tz_offset(tz: &str, date: &str) -> Option<String> {
    if tz == "PT" {
        let naive = NaiveDate::parse_from_str(date, "%Y-%m-%d").ok()?;
        return Some(if is_us_dst(naive) {
            "-07:00".to_string()
        } else {
            "-08:00".to_string()
        });
    }
    let tz_str = normalize_timezone(tz);
    get_utc_map().get(&tz_str).cloned()
}

pub(crate) fn parse_deadline_to_rfc3339(deadline: &str, tz: &str) -> Option<String> {
    let date_part = deadline.split(' ').nth(0).unwrap_or(deadline);
    let tz_offset = resolve_tz_offset(tz, date_part)?;
    Some(if deadline.contains(' ') {
        format!(
            "{}T{}{}",
            date_part,
            deadline.split(' ').nth(1).unwrap_or("00:00:00"),
            tz_offset
        )
    } else {
        format!("{}T23:59:59{}", deadline, tz_offset)
    })
}

const RANK_OPTIONS: &[(&str, &str)] = &[
    ("A", "CCF A"),
    ("B", "CCF B"),
    ("C", "CCF C"),
    ("N", "Non-CCF"),
];

fn get_utc_map() -> &'static HashMap<String, String> {
    UTC_MAP.get_or_init(|| {
        let mut utc_map = HashMap::new();
        for i in -12..=14 {
            let offset_str = if i >= 0 {
                format!("+{:02}:00", i)
            } else {
                format!("-{:02}:00", -i)
            };
            let key = if i >= 0 {
                format!("UTC+{}", i)
            } else {
                format!("UTC{}", i)
            };
            utc_map.insert(key, offset_str);
        }
        utc_map.insert("AoE".to_string(), "-12:00".to_string());
        utc_map.insert("UTC".to_string(), "+00:00".to_string());
        utc_map
    })
}

fn get_from_local_storage(key: &str) -> Option<String> {
    window()
        .and_then(|window| window.local_storage().ok().flatten())
        .and_then(|storage| storage.get_item(key).ok().flatten())
}

fn set_in_local_storage(key: &str, value: &str) {
    if let Some(storage) = window().and_then(|window| window.local_storage().ok().flatten()) {
        let _ = storage.set_item(key, value);
    }
}

#[cfg(test)]
mod historical_deadline_tests {
    use super::*;

    fn submission_fixture() -> Conference {
        serde_json::from_value(serde_json::json!({
            "title": "TEST", "description": "Test conference", "sub": "AI",
            "rank": {"ccf": "A"}, "dblp": "test",
            "confs": [{
                "year": 2027, "id": "test27", "link": "https://example.org",
                "timeline": [
                    {"abstract_deadline": "2027-05-30 10:00:00", "deadline": "2027-06-01 10:00:00",
                     "rebuttal_deadline": "2027-06-05 10:00:00", "decision_deadline": "2027-06-10 10:00:00"},
                    {"abstract_deadline": "2027-06-15 10:00:00", "deadline": "2027-06-20 10:00:00",
                     "rebuttal_deadline": "2027-06-22 10:00:00", "decision_deadline": "2027-06-25 10:00:00"}
                ],
                "timezone": "UTC", "date": "July 1-5, 2027",
                "opening": "2027-07-01 08:00:00", "place": "Virtual"
            }]
        })).unwrap()
    }

    fn submission_items(conference: Conference, reference: &str, only: bool) -> Vec<ConfItem> {
        build_conf_items(
            vec![conference],
            &[],
            &HashSet::new(),
            &HashMap::new(),
            "UTC",
            DateTime::parse_from_rfc3339(reference)
                .unwrap()
                .with_timezone(&Utc),
            only,
        )
    }

    #[test]
    fn submission_only_selects_both_submission_types_across_rounds() {
        for (reference, expected_type, expected_deadline) in [
            ("2027-05-29T10:00:00Z", 0, "2027-05-30 10:00:00"),
            ("2027-05-30T10:00:00Z", 1, "2027-06-01 10:00:00"),
            ("2027-06-03T10:00:00Z", 0, "2027-06-15 10:00:00"),
            ("2027-06-15T10:00:00Z", 1, "2027-06-20 10:00:00"),
        ] {
            let items = submission_items(submission_fixture(), reference, true);
            let item = &items[0];
            assert_eq!(item.status, "RUN");
            assert_eq!(item.deadline_type, expected_type);
            assert_eq!(item.deadline, expected_deadline);
            assert_eq!(item.ddls.len(), 4);
            assert!(item.ddls.iter().all(|point| point.r#type <= 1));
            assert!(item.opening.is_none());
            for round in [1, 2] {
                let types: Vec<_> = item
                    .ddls
                    .iter()
                    .filter(|point| point.round == round)
                    .map(|point| point.r#type)
                    .collect();
                assert_eq!(types, [0, 1]);
            }
            let (google, _) = build_calendar_urls(item);
            assert_eq!(google.len(), 4);
            assert!(google.iter().all(|(label, _)| label.contains("Submission")));
        }
    }

    #[test]
    fn next_submission_supplements_an_earlier_non_submission_milestone() {
        for (reference, only, primary, supplemental) in [
            ("2027-06-09T10:00:00Z", false, 3, Some((0, "2027-06-15 10:00:00"))),
            ("2027-06-09T10:00:00Z", true, 0, None),
            ("2027-06-10T10:00:00Z", false, 0, None),
            ("2027-06-20T10:00:00Z", false, 2, None),
            ("2027-07-01T08:00:00Z", false, 3, None),
        ] {
            let items = submission_items(submission_fixture(), reference, only);
            assert_eq!(items[0].deadline_type, primary);
            assert_eq!(
                items[0].next_submission.as_ref()
                    .map(|(kind, deadline)| (*kind, deadline.as_str())),
                supplemental,
            );
        }
    }

    #[test]
    fn next_submission_omits_naacl_arr_commitment_without_changing_primary() {
        let mut conference = submission_fixture();
        let edition = &mut conference.confs[0];
        edition.timezone = "UTC-12".to_string();
        edition.timeline = serde_json::from_value(serde_json::json!([
            {"deadline": "2026-10-12 23:59:59", "rebuttal_deadline": "2026-11-30 23:59:59",
             "comment": "ARR Submission"},
            {"deadline": "2026-12-23 23:59:59", "decision_deadline": "2027-02-10 23:59:59",
             "comment": "NAACL commitment after ARR meta-reviews; reviewed papers only"}
        ])).unwrap();

        let items = submission_items(conference.clone(), "2026-11-30T12:00:00Z", false);
        assert_eq!(items[0].deadline_type, 2);
        assert_eq!(items[0].deadline, "2026-11-30 23:59:59");
        assert!(items[0].next_submission.is_none());

        let items = submission_items(conference, "2026-12-01T12:00:00Z", false);
        assert_eq!(items[0].deadline_type, 1);
        assert_eq!(items[0].deadline, "2026-12-23 23:59:59");
    }

    #[test]
    fn next_submission_keeps_fast_fall_deadline_during_spring_decision() {
        let mut conference = submission_fixture();
        let edition = &mut conference.confs[0];
        edition.year = 2028;
        edition.opening = None;
        edition.timezone = "AoE".to_string();
        edition.timeline = serde_json::from_value(serde_json::json!([
            {"deadline": "2027-03-16 23:59:59", "rebuttal_deadline": "2027-05-19 23:59:59",
             "decision_deadline": "2027-06-03 23:59:59", "comment": "Spring deadline; USENIX preliminary CFP"},
            {"deadline": "2027-09-07 23:59:59", "rebuttal_deadline": "2027-11-17 23:59:59",
             "decision_deadline": "2027-12-07 23:59:59", "comment": "Fall deadline; USENIX preliminary CFP"}
        ])).unwrap();

        let items = submission_items(conference, "2027-05-20T12:00:00Z", false);
        assert_eq!(items[0].deadline_type, 3);
        assert_eq!(items[0].deadline, "2027-06-03 23:59:59");
        assert_eq!(
            items[0].next_submission,
            Some((1, "2027-09-07 23:59:59".to_string())),
        );
    }

    #[test]
    fn commitment_round_matches_labels_but_not_notes_about_other_deadlines() {
        for comment in [
            "ARR commitment; reviewed papers only",
            "Commitment deadline for long research papers reviewed by ARR",
            "Reviewed-paper commitment, round 1",
            "Regular papers, ARR commitment",
            "Conference COMMITMENT for reviewed papers",
        ] {
            assert!(is_commitment_round(Some(comment)), "{comment}");
        }
        for comment in [
            "ARR Submission",
            "Direct submissions; ARR commitment deadline: August 1, 2022, 23:59 UTC-12",
        ] {
            assert!(!is_commitment_round(Some(comment)), "{comment}");
        }
    }

    #[test]
    fn submission_date_uses_source_timezone_on_cards_and_selected_timezone_in_rows() {
        let deadline = "2027-01-19 23:59:59";
        assert_eq!(
            format_deadline_display(deadline, "AoE"),
            "23:59, Jan 19, 2027 (AoE)",
        );
        assert_eq!(
            format_legacy_deadline_display(deadline, "AoE", "UTC"),
            "Wed Jan 20th 2027 11:59:59 UTC (2027-01-19 23:59:59 UTC-12)",
        );
        assert_eq!(
            format_legacy_deadline_display(deadline, "AoE", "Pacific/Honolulu"),
            "Wed Jan 20th 2027 01:59:59 Pacific/Honolulu (2027-01-19 23:59:59 UTC-12)",
        );
    }

    #[test]
    fn submission_scope_ends_at_last_paper_and_full_scope_restores_other_events() {
        let conference = submission_fixture();
        for reference in ["2027-06-20T10:00:00Z", "2027-06-26T10:00:00Z"] {
            let only = submission_items(conference.clone(), reference, true);
            assert_eq!(only[0].status, "FIN");
            assert_eq!(only[0].remain, 0);
            assert_eq!(only[0].deadline_type, 1);
            assert!(
                detail_time_points(&only[0])
                    .iter()
                    .all(|point| point.r#type <= 1)
            );
            let full = submission_items(conference.clone(), reference, false);
            assert_eq!(full[0].status, "RUN");
            assert_eq!(
                full[0].deadline_type,
                if reference.starts_with("2027-06-20") {
                    2
                } else {
                    4
                }
            );
            assert_eq!(detail_time_points(&full[0]).len(), 9);
        }
    }

    #[test]
    fn unpublished_submission_round_stays_tbd_and_keeps_estimates() {
        let mut conference = submission_fixture();
        let mut previous = conference.confs[0].clone();
        previous.year = 2026;
        previous.id = "test26".to_string();
        previous.timeline = vec![
            serde_json::from_value(serde_json::json!({
                "abstract_deadline": "2026-06-15 10:00:00", "deadline": "2026-06-20 10:00:00"
            }))
            .unwrap(),
        ];
        let edition = &mut conference.confs[0];
        edition.timeline[1].deadline = "TBD".to_string();
        conference.confs.push(previous);
        for (reference, expected) in [
            ("2027-06-14T10:00:00Z", "RUN"),
            ("2027-06-15T10:00:00Z", "TBD"),
            ("2027-07-01T08:00:00Z", "FIN"),
        ] {
            let items = submission_items(conference.clone(), reference, true);
            let item = items.iter().find(|item| item.id == "test27").unwrap();
            assert_eq!(item.status, expected);
            if expected == "TBD" {
                assert_eq!(item.deadline, "TBD");
                assert_eq!(item.estimated_deadlines.len(), 2);
                assert!(
                    item.estimated_deadlines
                        .iter()
                        .any(|estimate| estimate.is_abstract)
                );
                assert!(
                    item.estimated_deadlines
                        .iter()
                        .any(|estimate| !estimate.is_abstract)
                );
            }
        }
    }

    #[test]
    fn submission_only_tbd_uses_known_opening_across_calendar_years() {
        let mut conference = submission_fixture();
        conference.confs[0].year = 2026;
        conference.confs[0].timeline[1].deadline = "TBD".to_string();
        let items = submission_items(conference, "2027-06-16T10:00:00Z", true);
        assert_eq!(items[0].status, "TBD");
        assert!(items[0].opening.is_none());
    }

    #[test]
    fn opening_uses_the_edition_timezone_and_only_extends_detail_deadlines() {
        for (timezone, opening, utc) in [
            ("UTC+8", "2027-06-20 08:00:00", "2027-06-20T00:00:00+00:00"),
            ("AoE", "2027-06-20 08:00:00", "2027-06-20T20:00:00+00:00"),
            ("PT", "2027-06-20 08:00:00", "2027-06-20T15:00:00+00:00"),
            ("PT", "2027-01-20 08:00:00", "2027-01-20T16:00:00+00:00"),
        ] {
            let conference: Conference = serde_json::from_value(serde_json::json!({
                "title": "TEST", "description": "Test conference", "sub": "AI",
                "rank": {"ccf": "A"}, "dblp": "test",
                "confs": [{
                    "year": 2027, "id": "test27", "link": "https://example.org",
                    "timeline": [{"deadline": "2026-10-01 23:59:59"}, {"deadline": "2026-12-01 23:59:59"}],
                    "timezone": timezone, "date": "June 20-25, 2027", "opening": opening, "place": "Virtual"
                }]
            })).unwrap();
            let reference = DateTime::parse_from_rfc3339("2027-01-01T00:00:00Z")
                .unwrap()
                .with_timezone(&Utc);
            let items = build_conf_items(
                vec![conference],
                &[],
                &HashSet::new(),
                &HashMap::new(),
                "UTC",
                reference,
                false,
            );
            let conf = &items[0];
            assert_eq!(conf.ddls.len(), 2);
            assert_eq!(conf.status, "RUN");
            assert_eq!(conf.deadline_type, 4);
            let points = detail_time_points(conf);
            assert_eq!(points.len(), 3);
            let point = points.last().unwrap();
            assert_eq!(point.timepoint.to_rfc3339(), utc);
            assert_eq!(point.r#type, 4);
            assert_eq!(point.round, 0);
            assert_eq!(
                points.iter().find(|point| point.timepoint > reference),
                Some(point)
            );
            let (google, _) = build_calendar_urls(conf);
            assert_eq!(google.last().unwrap().0, "Conference Opening");
            assert!(!build_conference_ical(conf).contains("Round 0"));
        }
    }

    #[test]
    fn fin_changes_at_the_opening_instant_even_with_unknown_submission_dates() {
        let opening = DateTime::parse_from_rfc3339("2027-06-20T00:00:00Z")
            .unwrap()
            .with_timezone(&Utc);
        for submission in ["2026-12-01 23:59:59", "TBD"] {
            let conference: Conference = serde_json::from_value(serde_json::json!({
                "title": "TEST", "description": "Test conference", "sub": "AI",
                "rank": {"ccf": "A"}, "dblp": "test",
                "confs": [{
                    "year": 2027, "id": "test27", "link": "https://example.org",
                    "timeline": [{"deadline": submission}], "timezone": "UTC+8",
                    "date": "June 20-25, 2027", "opening": "2027-06-20 08:00:00", "place": "Virtual"
                }]
            }))
            .unwrap();
            for (reference, finished) in [
                (opening - Duration::seconds(1), false),
                (opening, true),
                (opening + Duration::seconds(1), true),
            ] {
                let items = build_conf_items(
                    vec![conference.clone()],
                    &[],
                    &HashSet::new(),
                    &HashMap::new(),
                    "UTC",
                    reference,
                    false,
                );
                assert_eq!(items[0].status == "FIN", finished);
            }
        }
    }

    #[test]
    fn unknown_historical_deadlines_stay_out_of_the_active_list() {
        let current_year = chrono::Utc::now().year();
        for edition_year in [current_year - 1, current_year, current_year + 1] {
            let conference: Conference = serde_json::from_value(serde_json::json!({
                "title": "TEST", "description": "Test conference", "sub": "AI",
                "rank": {"ccf": "A"}, "dblp": "test",
                "confs": [
                    {
                        "year": edition_year - 1, "id": "previous", "link": "https://example.org",
                        "timeline": [{"deadline": format!("{}-01-15 23:59:59", edition_year - 1)}],
                        "timezone": "AoE", "date": "Unknown", "place": "Virtual"
                    },
                    {
                        "year": edition_year, "id": "unknown", "link": "https://example.org",
                        "timeline": [{"deadline": "TBD", "comment": "Clock not published"}],
                        "timezone": "AoE", "date": "Unknown", "place": "Virtual"
                    }
                ]
            }))
            .unwrap();
            let items = build_conf_items(
                vec![conference],
                &[],
                &HashSet::new(),
                &HashMap::new(),
                "UTC",
                chrono::Utc::now(),
                false,
            );
            let unknown = items.iter().find(|item| item.id == "unknown").unwrap();
            assert_eq!(unknown.deadline, "TBD");
            assert_eq!(unknown.comment.as_deref(), Some("Clock not published"));
            if edition_year < current_year {
                assert_eq!(unknown.status, "FIN");
                assert!(unknown.estimated_deadlines.is_empty());
                assert!(
                    !items
                        .iter()
                        .filter(|item| item.status != "FIN")
                        .any(|item| item.id == "unknown")
                );
            } else {
                assert_eq!(unknown.status, "TBD");
                assert!(!unknown.estimated_deadlines.is_empty());
            }
        }
    }

    #[test]
    fn favorites_only_receive_priority_before_the_conference_ends() {
        assert_eq!(favorite_sort_group("RUN", true), 0);
        assert_eq!(favorite_sort_group("TBD", true), 0);
        assert_eq!(favorite_sort_group("RUN", false), 1);
        assert_eq!(favorite_sort_group("FIN", true), 2);
        assert_eq!(favorite_sort_group("FIN", false), 2);
    }

    #[test]
    fn star_count_sort_keeps_active_conferences_before_finished_ones() {
        assert!(star_count_sort_key("RUN", 2) < star_count_sort_key("RUN", 1));
        assert!(star_count_sort_key("TBD", 0) < star_count_sort_key("FIN", 100));
        assert_eq!(star_count_sort_key("FIN", 5), star_count_sort_key("FIN", 5));
    }

    #[test]
    fn conference_calendar_includes_every_known_deadline_across_rounds() {
        let conference: Conference = serde_json::from_value(serde_json::json!({
            "title": "ICLR", "description": "Test conference", "sub": "AI",
            "rank": {"ccf": "A"}, "dblp": "iclr",
            "confs": [{
                "year": 2027, "id": "iclr27", "link": "https://iclr.cc/",
                "timeline": [
                    {"abstract_deadline": "2026-09-18 23:59:59", "deadline": "2026-09-25 23:59:59", "comment": "Track A"},
                    {"deadline": "2026-10-25 23:59:59", "rebuttal_deadline": "2026-11-18 23:59:59", "decision_deadline": "2026-12-16 23:59:59", "comment": "Track B"}
                ],
                "timezone": "AoE", "date": "April 2027", "place": "San Francisco"
            }]
        }))
        .unwrap();
        let items = build_conf_items(
            vec![conference],
            &[],
            &HashSet::new(),
            &HashMap::new(),
            "Asia/Shanghai",
            Utc::now(),
            false,
        );
        let conf = items.iter().find(|item| item.id == "iclr27").unwrap();
        let (google, icloud) = build_calendar_urls(conf);
        assert_eq!(google.len(), 5);
        assert!(google.iter().all(|(_, url)| {
            url.starts_with("https://calendar.google.com/calendar/render?action=TEMPLATE&")
        }));
        assert!(google.iter().any(|(label, url)| {
            label == "Round 2 Rebuttal Submission"
                && url.contains("dates=20261119T115959Z/20261119T120059Z")
        }));
        for (label, comment) in [
            ("Round 1 Paper Submission", "Track A"),
            ("Round 2 Paper Submission", "Track B"),
        ] {
            let url = &google.iter().find(|(event, _)| event == label).unwrap().1;
            assert!(urlencoding::decode(url).unwrap().contains(comment));
        }
        let icloud = icloud.unwrap();
        let encoded = icloud
            .strip_prefix("data:text/calendar;charset=utf-8,")
            .unwrap();
        let calendar = urlencoding::decode(encoded).unwrap();
        assert_eq!(calendar.matches("BEGIN:VEVENT\r\n").count(), 5);
        for summary in [
            "ICLR 2027 Round 1 Abstract Submission",
            "ICLR 2027 Round 1 Paper Submission",
            "ICLR 2027 Round 2 Paper Submission",
            "ICLR 2027 Round 2 Rebuttal Submission",
            "ICLR 2027 Round 2 Final Decisions",
        ] {
            assert!(calendar.contains(&format!("SUMMARY:{summary}\r\n")));
        }
        assert!(calendar.contains("DTSTART:20261119T115959Z\r\n"));
        assert!(calendar.contains("DESCRIPTION:Track A\\nTest conference"));
        assert!(calendar.contains("DESCRIPTION:Track B\\nTest conference"));
    }

    fn acceptance_catalog(key: Option<&str>, title: &str, sub: &str) -> Conference {
        serde_json::from_value(serde_json::json!({
            "conference_key": key, "title": title, "description": "Test conference",
            "sub": sub, "rank": {"ccf": "A"}, "dblp": "test", "confs": []
        })).unwrap()
    }

    fn acceptance_record(key: Option<&str>, title: &str, year: i32, label: &str) -> ConfAccRate {
        serde_json::from_value(serde_json::json!({
            "conference_key": key, "title": title,
            "accept_rates": [{"year": year, "str": label}]
        })).unwrap()
    }

    #[test]
    fn acceptance_collisions_preserve_sec_and_fse_datasets() {
        let catalog = vec![
            acceptance_catalog(Some("DS/sec"), "SEC", "DS"),
            acceptance_catalog(Some("SC/sec"), "SEC", "SC"),
            acceptance_catalog(Some("SC/fse"), "FSE", "SC"),
            acceptance_catalog(Some("SE/fse"), "FSE", "SE"),
        ];
        let records = vec![
            acceptance_record(Some("DS/sec"), "SEC", 2023, "25.4%(18/71 23')"),
            acceptance_record(Some("SC/sec"), "SEC", 2026, "23.8%(39/164 26')"),
            acceptance_record(Some("SC/fse"), "FSE", 2026, "28.1%(55/196 26')"),
            acceptance_record(Some("SE/fse"), "FSE", 2026, "26.4%(211/799 26')"),
        ];
        let rates = build_acceptance_rate_map(records, &catalog);
        for (conference, expected) in catalog.iter().zip([
            "25.4%(18/71 23')", "23.8%(39/164 26')",
            "28.1%(55/196 26')", "26.4%(211/799 26')",
        ]) {
            assert_eq!(recent_acceptance_rates(
                conference.conference_key.as_deref(), &conference.sub, &conference.title, 2026, &rates,
            ).as_deref(), Some(expected));
        }
        assert!(recent_acceptance_rates(Some("SC/sec"), "SC", "SEC", 2023, &rates).is_none());
    }

    #[test]
    fn acceptance_legacy_title_payload_rejects_catalog_collisions_even_with_one_record() {
        let catalog = vec![
            acceptance_catalog(Some("SC/fse"), "FSE", "SC"),
            acceptance_catalog(Some("SE/fse"), "FSE", "SE"),
        ];
        let rates = build_acceptance_rate_map(vec![
            acceptance_record(None, "FSE", 2026, "26.4%(211/799 26')"),
        ], &catalog);
        assert!(rates.is_empty());
    }

    #[test]
    fn acceptance_legacy_duplicate_payload_does_not_choose_a_winner() {
        let catalog = vec![acceptance_catalog(None, "FSE", "SE")];
        let rates = build_acceptance_rate_map(vec![
            acceptance_record(None, "FSE", 2026, "28.1%(55/196 26')"),
            acceptance_record(None, "FSE", 2026, "26.4%(211/799 26')"),
        ], &catalog);
        assert!(rates.is_empty());
    }

    #[test]
    fn acceptance_fresh_rates_work_with_legacy_catalog_by_category() {
        let catalog = vec![
            acceptance_catalog(None, "FSE", "SC"),
            acceptance_catalog(None, "FSE", "SE"),
        ];
        let rates = build_acceptance_rate_map(vec![
            acceptance_record(Some("SC/fse"), "FSE", 2026, "28.1%(55/196 26')"),
            acceptance_record(Some("SE/fse"), "FSE", 2026, "26.4%(211/799 26')"),
        ], &catalog);
        assert_eq!(recent_acceptance_rates(None, "SC", "FSE", 2026, &rates).as_deref(), Some("28.1%(55/196 26')"));
        assert_eq!(recent_acceptance_rates(None, "SE", "FSE", 2026, &rates).as_deref(), Some("26.4%(211/799 26')"));
    }

    #[test]
    fn acceptance_unique_legacy_payload_and_srt_alias_keep_historical_rates() {
        for key in [Some("CG/eusipco"), None] {
            let catalog = vec![acceptance_catalog(key, "EUSIPCO", "CG")];
            let record = serde_json::from_value(serde_json::json!({
                "title": "EUSIPCO", "accept_rates": [
                    {"year": 2017, "str": "63.2%(461/730 17')"},
                    {"year": 2020, "srt": "60.2%(499/829 20')"},
                    {"year": 2018, "str": "57.7%(409/709 18')"}
                ]
            })).unwrap();
            let rates = build_acceptance_rate_map(vec![record], &catalog);
            assert_eq!(recent_acceptance_rates(key, "CG", "EUSIPCO", 2026, &rates).as_deref(),
                       Some("60.2%(499/829 20')  ·  57.7%(409/709 18')"));
            assert_eq!(recent_acceptance_rates(key, "CG", "EUSIPCO", 2017, &rates).as_deref(),
                       Some("63.2%(461/730 17')"));
        }
    }

    #[test]
    fn acceptance_stable_key_survives_title_rename() {
        let catalog = vec![acceptance_catalog(Some("AI/nips"), "NeurIPS", "AI")];
        let rates = build_acceptance_rate_map(vec![
            acceptance_record(Some("AI/nips"), "NIPS", 2025, "Test label"),
        ], &catalog);
        assert_eq!(recent_acceptance_rates(Some("AI/nips"), "AI", "NeurIPS", 2026, &rates).as_deref(), Some("Test label"));
    }


    #[test]
    fn acceptance_recent_history_stays_with_its_own_conference() {
        let catalog = vec![
            acceptance_catalog(Some("SC/fse"), "FSE", "SC"),
            acceptance_catalog(Some("SE/fse"), "FSE", "SE"),
        ];
        let records = serde_json::from_value(serde_json::json!([
            {"conference_key": "SC/fse", "title": "FSE", "accept_rates": [
                {"year": 2024, "str": "27.4%(48/175 24')"},
                {"year": 2026, "str": "28.1%(55/196 26')"}
            ]},
            {"conference_key": "SE/fse", "title": "FSE", "accept_rates": [
                {"year": 2025, "str": "26.2%(135/515 25')"},
                {"year": 2026, "str": "26.4%(211/799 26')"}
            ]}
        ])).unwrap();
        let rates = build_acceptance_rate_map(records, &catalog);
        assert_eq!(recent_acceptance_rates(Some("SC/fse"), "SC", "FSE", 2026, &rates).as_deref(),
                   Some("28.1%(55/196 26')  ·  27.4%(48/175 24')"));
        assert_eq!(recent_acceptance_rates(Some("SE/fse"), "SE", "FSE", 2026, &rates).as_deref(),
                   Some("26.4%(211/799 26')  ·  26.2%(135/515 25')"));
        assert_eq!(recent_acceptance_rates(Some("SC/fse"), "SC", "FSE", 2025, &rates).as_deref(),
                   Some("27.4%(48/175 24')"));
    }

}
