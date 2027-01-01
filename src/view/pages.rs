use super::{CONFIRMATION, Page, Wizard};
use bd_gui::{
    ActionAvailability, ButtonVariant, Role, action_button, card, col, color, row, section_label,
};
use bd_gui::{
    prelude::*,
    ui::{Context, Div, div, px},
};
use bd_installer::plan::{DISK_MIB, KEYMAPS, Mode, TIMEZONES, VIRTUAL_ID};

fn title(text: &str, detail: &str) -> Div {
    col()
        .gap_1()
        .child(
            div()
                .text_size(bd_gui::TypeScale::xl())
                .child(text.to_owned()),
        )
        .child(
            div()
                .text_color(color(Role::Muted))
                .child(detail.to_owned()),
        )
}
fn available(v: bool) -> ActionAvailability {
    if v {
        ActionAvailability::Ready
    } else {
        ActionAvailability::Disabled
    }
}
impl Wizard {
    pub fn target_page(&self, cx: &mut Context<Self>) -> Div {
        col().gap_4().child(title("Choose an installation plan","Both choices are synthetic. This development tool cannot select or write a physical disk."))
            .child(col().gap_2().child(section_label("Synthetic target")).child(format!("{VIRTUAL_ID} · {DISK_MIB} MiB virtual image · GPT / EFI"))
                .child("A new sparse regular file, not an actual disk or an installed operating system."))
            .child(col().gap_2().child(section_label("Installation mode"))
                .child(action_button("full","Full-disk virtual fixture",if self.mode==Mode::FullDisk{ButtonVariant::Primary}else{ButtonVariant::Secondary},ActionAvailability::Ready,cx.listener(|v,_,_,cx|{v.mode=Mode::FullDisk;cx.notify();})))
                .child("Build a new 1 GiB regular-file image with a FAT32 EFI partition and Btrfs subvolumes.")
                .child(action_button("sibling","Sibling installation preview",if self.mode==Mode::Sibling{ButtonVariant::Primary}else{ButtonVariant::Secondary},ActionAvailability::Ready,cx.listener(|v,_,_,cx|{v.mode=Mode::Sibling;cx.notify();})))
                .child("Plan an independent @vesper root and separate home without touching existing roots, partition table or EFI. Execution unavailable."))
            .child(col().gap_2().child(section_label("New disposable output directory")).child(self.destination.clone())
                .child("Only a new /tmp/vesper-installer-NAME directory is permitted. Nothing is created until confirmation."))
            .child(row().justify_end().child(action_button("next","Continue",ButtonVariant::Primary,ActionAvailability::Ready,cx.listener(|v,_,_,cx|{v.page=Page::Configuration;cx.notify();}))))
    }
    pub fn config_page(&self, cx: &mut Context<Self>) -> Div {
        col().gap_4().child(title("Configure the fixture","These values describe a future installation. No real user, password, locale or input settings are changed."))
            .child(col().gap_2().child(section_label("Timezone")).child(row().flex_wrap().gap_2().children(TIMEZONES.into_iter().enumerate().map(|(i,name)|action_button(name,name,if i==self.timezone{ButtonVariant::Primary}else{ButtonVariant::Secondary},ActionAvailability::Ready,cx.listener(move|v,_,_,cx|{v.timezone=i;cx.notify();}))))))
            .child(col().gap_2().child(section_label("Keyboard layout")).child(row().flex_wrap().gap_2().children(KEYMAPS.into_iter().enumerate().map(|(i,name)|action_button(name,name,if i==self.keymap{ButtonVariant::Primary}else{ButtonVariant::Secondary},ActionAvailability::Ready,cx.listener(move|v,_,_,cx|{v.keymap=i;cx.notify();}))))))
            .child(col().gap_2().child(section_label("Proposed account name")).child(self.username.clone()).child("No password field. No real account is created; the fixture cannot log in."))
            .child(row().justify_between().child(action_button("back","Back",ButtonVariant::Secondary,ActionAvailability::Ready,cx.listener(|v,_,_,cx|{v.page=Page::Target;cx.notify();})))
                .child(action_button("plan","Build plan",ButtonVariant::Primary,ActionAvailability::Ready,cx.listener(|v,_,_,cx|v.review(cx)))))
    }
    pub fn review_page(&self, cx: &mut Context<Self>) -> Div {
        let Some((plan, digest)) = &self.reviewed else {
            return col().child("No plan reviewed.");
        };
        let mut layout = col().gap_2();
        for p in &plan.partitions {
            layout = layout.child(
                row()
                    .gap_2()
                    .child(div().w(px(160.)).child(p.name.clone()))
                    .child(format!(
                        "{} · {} MiB at {} MiB",
                        p.filesystem, p.size_mib, p.start_mib
                    )),
            );
        }
        for sub in &plan.subvolumes {
            layout = layout.child(
                row()
                    .gap_2()
                    .child(div().w(px(160.)).child(sub.name.clone()))
                    .child(format!("{} · {}", sub.mount, plan.compression)),
            );
        }
        for item in &plan.preserve {
            layout = layout.child(div().text_color(color(Role::Accent)).child(item.clone()));
        }
        col().gap_4()
            .child(title("Review the exact plan","Nothing has been written. Review all operations before confirming."))
            .child(col().gap_2().child(section_label("Target and mode")).child(plan.mode.name()).child(format!("{} · {} MiB",plan.target_id,plan.target_size_mib)).child(plan.destination.display().to_string()))
            .child(col().gap_2().child(section_label("Filesystem layout")).child(layout).when(plan.executable,|d|d.child("EFI → /efi. Only a nonbootable README marker; no bootloader is installed.")))
            .child(col().gap_2().child(section_label("Proposed configuration")).child(format!("Timezone {} · Keymap {} · User {}",plan.timezone,plan.keymap,plan.username))
                .child(div().text_size(bd_gui::TypeScale::sm()).text_color(color(Role::Muted)).child(format!("Review SHA-256: {digest}"))))
            .child(card().p_3().child(section_label("Explicit confirmation"))
                .when(plan.executable,|d|d.child(format!("Type {CONFIRMATION} to allow creating and verifying the new regular-file image. It will NOT boot.")).child(self.confirmation.clone()))
                .when(!plan.executable,|d|d.child("Sibling planning only. No Apply until validated in a real isolated guest.")))
            .child(row().justify_between().child(action_button("cancel","Cancel review",ButtonVariant::Secondary,available(!self.busy),cx.listener(|v,_,_,cx|v.cancel(cx))))
                .child(action_button("apply",if self.busy{"Creating fixture…"}else{"Create virtual image"},ButtonVariant::Primary,available(self.can_apply(cx)),cx.listener(|v,_,_,cx|v.apply(cx)))))
    }
    pub fn result_page(&self, cx: &mut Context<Self>) -> Div {
        let mut result = col().gap_4().child(title(
            "Verification result",
            "Development-only artifact; this is not an installed or bootable Vesper Linux system.",
        ));
        if let Some(receipt) = &self.receipt {
            result = result.child(
                col()
                    .gap_2()
                    .child(section_label("Verified image"))
                    .child(receipt.image.display().to_string())
                    .child(format!(
                        "{} MiB · NOT BOOTABLE",
                        receipt.image_bytes / (1024 * 1024)
                    ))
                    .child(
                        div()
                            .text_size(bd_gui::TypeScale::sm())
                            .child(format!("SHA-256: {}", receipt.sha256)),
                    )
                    .children(receipt.verified.iter().map(|item| {
                        div()
                            .text_color(color(Role::Accent))
                            .child(format!("✓ {item}"))
                    })),
            );
        } else {
            result = result.child(col().child(self.status.clone()));
        }
        result.child(action_button(
            "restart",
            "New plan",
            ButtonVariant::Secondary,
            ActionAvailability::Ready,
            cx.listener(|v, _, _, cx| {
                v.receipt = None;
                v.reviewed = None;
                v.page = Page::Target;
                cx.notify();
            }),
        ))
    }
}
