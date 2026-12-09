"""The text that players see, in en_us, ru_ru and uk_ua."""
import places
import pocket_lang

LANGS = ["en_us", "ru_ru", "uk_ua"]
M = "craftorio_idols"
TEXT = {
    f"itemGroup.{M}": ("Idols", "Идолы", "Ідоли"),
    f"block.{M}.global_idol": ("Global Idol", "Общий идол", "Спільний ідол"),
    f"block.{M}.departure_idol": ("Departure Idol", "Идол отправления", "Ідол відправлення"),
    f"{M}.name.spawn": ("Spawn", "Спавн", "Спавн"),
    # the menu
    f"{M}.menu.energy": ("Energy: %s", "Энергия: %s", "Енергія: %s"),
    f"{M}.menu.fuel": ("Add emeralds", "Добавить изумруды", "Додати смарагди"),
    f"{M}.menu.back": ("Back to the idols", "К списку идолов", "До списку ідолів"),
    f"{M}.menu.emerald": ("An emerald gives %s energy", "Изумруд даёт %s энергии", "Смарагд дає %s енергії"),
    f"{M}.menu.swap": ("Swap the idol", "Обменять идола", "Обміняти ідола"),
    # experience as the fuel
    f"{M}.menu.emerald_xp": ("%s points give %s energy", "%s опыта дают %s энергии", "%s досвіду дають %s енергії"),
    f"{M}.menu.old_emeralds": ("The slot only gives back old emeralds", "Из ячейки можно только забрать прежние изумруды",
                               "З комірки можна лише забрати колишні смарагди"),
    f"{M}.menu.charge": ("Charge with experience", "Зарядить опытом", "Зарядити досвідом"),
    f"{M}.menu.charge_levels": ("Your level: %s", "Ваш уровень: %s", "Ваш рівень: %s"),
    f"{M}.menu.charge_level": ("1 level now: %s points = %s energy", "1 уровень сейчас: %s очков = %s энергии",
                               "1 рівень зараз: %s очок = %s енергії"),
    f"{M}.menu.charge_whole": ("Not one whole level fits", "Не влезает ни одного целого уровня",
                               "Не вміщується жодного цілого рівня"),
    f"{M}.menu.charge_full": ("The idol is full", "Идол заряжен полностью", "Ідол заряджений повністю"),
    f"{M}.menu.charge_short": ("Too little experience", "Мало опыта", "Замало досвіду"),
    f"{M}.menu.charge_kept": ("Experience stays in the idol", "Опыт останется в идоле",
                                                                "Досвід залишиться в ідолі"),
    # the chooser of levels
    f"{M}.menu.pour_levels": ("Levels", "Уровней", "Рівнів"),
    f"{M}.menu.pour_all": ("All", "Все", "Усі"),
    f"{M}.menu.pour_sum": ("Levels: %s = points: %s", "Уровней: %s = очков: %s", "Рівнів: %s = очок: %s"),
    f"{M}.menu.pour_sum_energy": ("= energy: %s", "= энергии: %s", "= енергії: %s"),
    f"{M}.menu.pour_go": ("Charge", "Зарядить", "Зарядити"),
    f"{M}.menu.pour_changed": ("Your level or the idol changed", "Изменились уровень или идол",
                               "Змінився рівень або ідол"),
    f"{M}.menu.swap_in": ("Put in an idol to swap it for this one", "Положите идола, чтобы обменять его на этого",
                          "Покладіть ідола, щоб обміняти його на цього"),
    f"{M}.menu.swap_out": ("The old idol comes out here", "Здесь появится прежний идол", "Тут з'явиться попередній ідол"),
    f"{M}.menu.levels": ("Levels: %s", "Уровней: %s", "Рівнів: %s"),
    f"{M}.menu.rename": ("Save and close", "Сохранить и закрыть", "Зберегти і закрити"),
    f"{M}.menu.forget": ("Forget this idol?", "Забыть этого идола?", "Забути цього ідола?"),
    f"{M}.menu.empty": ("No other idols yet", "Других идолов пока нет", "Інших ідолів поки немає"),
    # an idol in the list: how far it is
    f"{M}.menu.blocks": ("%s m", "%s м", "%s м"),
    # the price of a jump that costs nothing: a short one, or from an idol of the server
    f"{M}.menu.free": ("Free", "Бесплатно", "Безкоштовно"),
    f"{M}.menu.km": ("%s km", "%s км", "%s км"),
    f"{M}.dimension.overworld": ("Overworld", "Верхний мир", "Верхній світ"),
    f"{M}.dimension.the_nether": ("Nether", "Незер", "Незер"),
    f"{M}.dimension.the_end": ("End", "Энд", "Енд"),
    f"{M}.menu.place": ("%s, %s, %s", "%s, %s, %s", "%s, %s, %s"),
    f"{M}.menu.cost": ("Costs %s energy; an emerald gives %s.", "Стоит %s энергии; изумруд даёт %s.",
                       "Коштує %s енергії; смарагд дає %s."),
    f"{M}.menu.cost_xp": ("Costs %s energy; %s points give %s.", "Стоит %s энергии; %s очков опыта дают %s.",
                          "Коштує %s енергії; %s очок досвіду дають %s."),
    # chat and action bar
    f"{M}.learned": ("Idol learned: %s", "Вы узнали идола: %s", "Ви дізналися про ідола: %s"),
    f"{M}.gone": ("This idol is gone", "Этого идола больше нет", "Цього ідола більше немає"),
    f"{M}.no_fuel": ("This idol has too few emeralds", "В идоле мало изумрудов", "В ідолі мало смарагдів"),
    f"{M}.no_energy": ("This idol has too little energy: charge it with experience",
                       "В идоле мало энергии: зарядите его опытом", "В ідолі мало енергії: зарядіть його досвідом"),
    f"{M}.not_taker": ("Only the owner of this land can take the emeralds",
                       "Забрать изумруды может только владелец этой земли",
                       "Забрати смарагди може лише власник цієї землі"),
    f"{M}.not_placer": ("Only the player who placed this idol can take the emeralds",
                        "Забрать изумруды может только тот, кто поставил идола",
                        "Забрати смарагди може лише той, хто поставив ідола"),
    f"{M}.no_levels": ("Not enough experience", "Не хватает опыта", "Не вистачає досвіду"),
    f"{M}.not_swapper": ("Only its owner can swap it", "Меняет только владелец", "Міняє лише власник"),
    f"{M}.same_look": ("It already looks like this", "Такой идол здесь уже стоит", "Такий ідол тут уже стоїть"),
    f"{M}.everyone": ("This idol belongs to everyone", "Этот идол общий для всех", "Цей ідол спільний для всіх"),
    # a player who destroyed an idol that was not his own
    f"death.attack.{M}.idol": ("%1$s destroyed an idol and paid for it", "%1$s разрушил идола и поплатился за это",
                               "%1$s зруйнував ідола і поплатився за це"),
    f"death.attack.{M}.idol.player": (
        "%1$s destroyed an idol and paid for it whilst fighting %2$s",
        "%1$s разрушил идола и поплатился за это, сражаясь с %2$s",
        "%1$s зруйнував ідола і поплатився за це, борючись із %2$s"),
    # the names of places
    **places.TEXT,
    # the totems
    **pocket_lang.TEXT,
}

# The texts of CUI's core, built into this mod (craftorio_ui::lang::core() of ../horizon-ui; a Rust test keeps them the
# same). The keys keep CUI's prefix.
CUI = {
    "craftorio_ui.checked": ("checked", "отмечено", "позначено"),
    "craftorio_ui.not_checked": ("not checked", "не отмечено", "не позначено"),
    "craftorio_ui.back": ("Back", "Назад", "Назад"),
    "craftorio_ui.close": ("Close", "Закрыть", "Закрити"),
    "craftorio_ui.done": ("Done", "Готово", "Готово"),
    "craftorio_ui.cancel": ("Cancel", "Отмена", "Скасувати"),
}


def files(looks, crafted):
    """{relative path: JSON value} of the language files, with the names of the looks. The item is called as the look that
    players craft."""
    text = {**TEXT, **CUI, **{f"{M}.look.{look['id']}": look["name"] for look in looks}}
    # Jade's names: a block's name in one value of a property
    text.update({f"block.{M}.idol.style.{key.rsplit('.', 1)[1]}": names for key, names in text.items() if key.startswith(f"{M}.look.")})
    text[f"block.{M}.idol"] = text[f"{M}.look.{crafted}"]
    return {f"assets/{M}/lang/{lang}.json": {key: names[n] for key, names in text.items()}
            for n, lang in enumerate(LANGS)}
