use gc_core::{BREAST_DONE_F, THIGH_DONE_F};
use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::{api, Ctx};

pub const SITE: &str = "https://howtocookathanksgivingturkey.com/";
const CHART: &str = "https://howtocookathanksgivingturkey.com/pages/turkey-cooking-time.html";
const CONVECTION: &str = "https://howtocookathanksgivingturkey.com/pages/convection-ovens.html";
const USDA_STUFFING: &str = "https://www.fsis.usda.gov/food-safety/safe-food-handling-and-preparation/poultry/turkey-basics-stuffing";
const USDA_ROASTING: &str = "https://www.fsis.usda.gov/food-safety/safe-food-handling-and-preparation/poultry/lets-talk-turkey-roasting";
const STUFFING_RECIPE: &str = "https://www.spendwithpennies.com/easy-stuffing-recipe/";

fn link(ctx: Ctx, label: &'static str, url: &'static str) -> impl IntoView {
    view! {
        <button
            class="btn"
            title=url
            on:click=move |_| {
                spawn_local(async move {
                    if let Err(e) = api::open_link(url).await {
                        ctx.fail(format!("Could not open the website: {e}"));
                    }
                })
            }
        >
            {label}
        </button>
    }
}

/// Credit to the recipe website and its tips, summarized in our own words.
#[component]
pub fn RecipePanel() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let t = move || ctx.settings.with(|s| s.temp_unit);
    let temp = move |f: u32| t().show(f);
    view! {
        <div class="recipe">
            <section class="card credit">
                <h2>"The recipe behind Gobble Clock"</h2>
                <p>
                    "Gobble Clock is built on the slow cook method from "
                    <strong>"How to Cook a Thanksgiving Turkey"</strong>
                    " at howtocookathanksgivingturkey.com. All credit for the method goes to the site's author. Gobble Clock only does the math and the reminders."
                </p>
                <p class="muted">"Visit the site for the full recipe, photos, the roasting time chart, testimonials and answers to common questions."</p>
                <div class="row">
                    {link(ctx, "Open the recipe website", SITE)}
                    {link(ctx, "Roasting time chart", CHART)}
                    {link(ctx, "Convection ovens", CONVECTION)}
                </div>
            </section>
            <div class="tips-grid">
                <section class="card">
                    <h3>"Before the day"</h3>
                    <ul class="tips">
                        <li>"Thaw the turkey completely in the refrigerator. The slow cook does not work on a frozen or partly frozen bird."</li>
                        <li>"A fresh, never frozen turkey skips thawing altogether."</li>
                        <li>"Check your oven with an oven thermometer. The method depends on the oven really being at the set temperature."</li>
                        <li>"Make sure the turkey fits in your roasting pan, with the lid on if you plan to cover it."</li>
                        <li>"Know the real weight. Leave out the giblets and any ice packed inside a fresh turkey."</li>
                        <li>"This method is meant for turkeys of 20 pounds or less."</li>
                    </ul>
                </section>
                <section class="card">
                    <h3>"Getting it ready"</h3>
                    <ul class="tips">
                        <li>"Take out the neck and giblets. It happens more than you think."</li>
                        <li>"Let it sit out of the refrigerator for about an hour so it is close to room temperature."</li>
                        <li>"Work melted butter under the breast skin, not on top. Fresh rosemary and thyme there add great flavor."</li>
                        <li>"A light sprinkle of salt and pepper on the outside is all it needs."</li>
                        <li>"Do not stuff it. The recipe's times are only for a turkey with nothing inside. Bake the stuffing in a separate dish."</li>
                        <li>"Breast up makes the thermometer check easier. Some cooks say breast down is juicier. Either way works."</li>
                        <li>"No water in the pan."</li>
                    </ul>
                </section>
                <section class="card">
                    <h3>"In the oven"</h3>
                    <ul class="tips">
                        <li>{move || format!("Start hot: {} for 20 minutes seals the outside.", temp(475))}</li>
                        <li>{move || format!("Then turn the oven down to {}. Do not take the turkey out and do not open the door. Let the oven cool down by itself.", temp(250))}</li>
                        <li>"Start the 20 minutes per pound timer the moment you turn the oven down."</li>
                        <li>"Keep the door shut. No basting and no peeking. Every opening lets heat out, and a low oven is slow to recover."</li>
                        <li>"Want to cover it? Wait about 15 minutes after turning the oven down, then put the lid on. Uncovered gives crispier skin."</li>
                        <li>"No lid? Foil works fine."</li>
                        <li>{move || format!("Skip the probe thermometer during cooking. Most cannot handle {} and placing one means opening the door.", temp(475))}</li>
                    </ul>
                </section>
                <section class="card">
                    <h3>"Finishing"</h3>
                    <ul class="tips">
                        <li>{move || format!("When the time is up, check it with a meat thermometer: {} in the breast and {} in the thigh.", temp(BREAST_DONE_F), temp(THIGH_DONE_F))}</li>
                        <li>"Fresh turkeys can cook faster. Check about two thirds of the way through the slow cook."</li>
                        <li>"At high elevation it will take longer, so plan extra time and trust the thermometer."</li>
                        <li>"Nervous about timing? Plan for it to be ready an hour early. It is easy to keep a turkey warm."</li>
                        <li>"Let it rest uncovered for at least 20 minutes before carving. The juices settle and it carves cleaner."</li>
                    </ul>
                </section>
            </div>
            <section class="card faq">
                <h3>"Why doesn't Gobble Clock stuff the turkey?"</h3>
                <p>"The recipe says not to put stuffing in the turkey, and its times are only for turkeys you do not stuff. Gobble Clock follows the recipe, so its main plan never stuffs the turkey."</p>
                <p>
                    {move || {
                        format!(
                            "There is a food safety reason too. The center of the stuffing has to reach {} to be safe. USDA says to cook stuffing in an oven set no lower than {}, and the recipe slow cooks at {}. USDA says: \"For optimal safety and uniform doneness, cook stuffing separately.\" Its roasting guide adds: \"For optimum safety, stuffing a turkey is not recommended.\"",
                            temp(165),
                            temp(325),
                            temp(250),
                        )
                    }}
                </p>
                <p>"Want stuffing? Choose \"In a separate dish\" on the Plan tab. Gobble Clock bakes it after the turkey comes out, while the turkey rests, and reminds you to check the center. Making a boxed stovetop mix instead? Choose \"No stuffing\" and follow the box."</p>
                <p>
                    {move || {
                        format!(
                            "Still want to stuff the turkey? Choose \"Inside the turkey (USDA)\". Gobble Clock then uses USDA's stuffed turkey times at {} for the whole cook instead of the recipe. USDA only lists times for whole turkeys of 8 to 24 pounds and turkey breasts of 6 to 8 pounds, so other sizes cannot be planned stuffed.",
                            temp(325),
                        )
                    }}
                </p>
                <p class="muted">"The default bake time for stuffing in a dish, 45 minutes at 350°F, comes from the Spend With Pennies easy stuffing recipe: 35 minutes covered, then 10 uncovered. Change it in Settings to match your own recipe."</p>
                <div class="row">
                    {link(ctx, "USDA: Turkey basics, stuffing", USDA_STUFFING)}
                    {link(ctx, "USDA: Turkey roasting times", USDA_ROASTING)}
                    {link(ctx, "Stuffing recipe", STUFFING_RECIPE)}
                </div>
            </section>
            <p class="small muted">"These tips are a short summary written for Gobble Clock. The full recipe and the author's own words are on howtocookathanksgivingturkey.com. Gobble Clock is an independent app and is not affiliated with or endorsed by the website or its author."</p>
        </div>
    }
}
