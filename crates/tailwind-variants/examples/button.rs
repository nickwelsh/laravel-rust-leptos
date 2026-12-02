use tailwind_variants::tv;

tv! {
    button {
        base: "inline-flex items-center",
        variants: {
            tone: { Primary => "bg-blue-600 text-white", Outline => "border bg-white" },
            size: { Small => "h-8 px-3", Medium => "h-9 px-4" },
        },
        defaults: { tone: Primary, size: Medium },
    }
}

fn main() {
    let button = button().tone(button::Tone::Outline).size(button::Size::Small);
    println!("Small outline button: {}", button.classes());

    let custom = button.class("px-6").explain();
    for (source, classes) in custom.contributions {
        println!("  {source:>5}  {classes}");
    }
    println!("Removed: {}", custom.removed.join(" "));
    println!("Final:   {}", custom.result);
}
