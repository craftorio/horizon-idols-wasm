"""The totems' text (the OpenSpec change idols-totems), in en_us, ru_ru and uk_ua: lang.py adds it."""
M = "craftorio_idols"
U = f"{M}.menu"
TEXT = {
    # named as vanilla's Totem of Undying (the owner, 0.3.3); the item ids stay straw_totem and wither_totem
    f"item.{M}.straw_totem": ("Totem of Teleportation", "Тотем телепортации", "Тотем телепортації"),
    f"item.{M}.wither_totem": ("Wither Totem of Teleportation", "Тотем телепортации иссушителя",
                               "Тотем телепортації візера"),
    # the tooltip
    f"{M}.totem.bound": ("Leads to: %s", "Ведёт к: %s", "Веде до: %s"),
    f"{M}.totem.unbound": ("Not bound", "Не привязан", "Не прив'язаний"),
    f"{M}.totem.home": ("Home: %s", "Дом: %s", "Дім: %s"),
    f"{M}.totem.no_home": ("No home", "Дом не выбран", "Дім не вибрано"),
    f"{M}.totem.charge": ("Charge: %s energy", "Заряд: %s энергии", "Заряд: %s енергії"),
    # the menu
    f"{U}.totem_unbound": ("Not bound", "Не привязан", "Не прив'язаний"),
    f"{U}.totem_wither": ("Wither Totem of Teleportation", "Тотем телепортации иссушителя",
                          "Тотем телепортації візера"),
    f"{U}.totem_home": ("Home: %s", "Дом: %s", "Дім: %s"),
    f"{U}.totem_hint": ("No home: press a house", "Нет дома: нажмите домик", "Без дому: тисніть будиночок"),
    f"{U}.totem_gems": ("Charge with emeralds", "Зарядить изумрудами", "Зарядити смарагдами"),
    f"{U}.totem_kept": ("The charge stays in the totem", "Заряд останется в тотеме", "Заряд залишиться в тотемі"),
    f"{U}.totem_charge": ("Charge: %s", "Заряд: %s", "Заряд: %s"),
    f"{U}.totem_price": ("The way home costs %s energy", "Путь домой стоит %s энергии", "Шлях додому коштує %s енергії"),
    f"{U}.totem_free": ("The way home is free", "Путь домой бесплатный", "Шлях додому безкоштовний"),
    f"{U}.totem_short": ("Not enough charge", "Мало заряда", "Замало заряду"),
    f"{U}.totem_bind_how": ("Right-click an idol with the totem", "Нажмите ПКМ тотемом по идолу",
                            "Натисніть ПКМ тотемом по ідолу"),
    f"{U}.totem_go": ("Go home", "Домой", "Додому"),
    f"{U}.totem_have": ("Your emeralds: %s", "Ваши изумруды: %s", "Ваші смарагди: %s"),
    f"{U}.gems_sum": ("Emeralds: %s = energy: %s", "Изумрудов: %s = энергии: %s", "Смарагдів: %s = енергії: %s"),
    f"{U}.totem_back": ("Back", "Назад", "Назад"),
    f"{U}.totem_going": ("To %s", "К: %s", "До: %s"),
    f"{U}.home_set": ("Make this the totem's home", "Сделать домом тотема", "Зробити домом тотема"),
    f"{U}.home_clear": ("The totem's home: press to clear", "Дом тотема: нажмите, чтобы убрать",
                        "Дім тотема: натисніть, щоб прибрати"),
    # the binding
    f"{U}.totem_now": ("Now", "Сейчас", "Зараз"),
    f"{U}.totem_new": ("New", "Новый", "Новий"),
    f"{U}.totem_bind_title": ("Bind the totem to this idol?", "Привязать тотем к этому идолу?",
                              "Прив'язати тотем до цього ідола?"),
    f"{U}.totem_bind_only": ("The totem will lead to this idol only.", "Тотем будет вести только к этому идолу.",
                             "Тотем вестиме лише до цього ідола."),
    f"{U}.totem_bind_forgets": ("It forgets %s.", "Он забудет: %s.", "Він забуде: %s."),
    f"{U}.totem_bind": ("Bind", "Привязать", "Прив'язати"),
    f"{U}.totem_cancel": ("Cancel", "Отмена", "Скасувати"),
    # the action bar
    f"{M}.totem_same": ("The totem is bound to this idol already", "Тотем уже привязан к этому идолу",
                        "Тотем уже прив'язаний до цього ідола"),
    f"{M}.totem_nobody": ("Nobody travels to this idol", "К этому идолу не перемещаются", "До цього ідола не переміщуються"),
    f"{M}.totem_cancelled": ("The teleport was cancelled", "Телепорт отменён", "Телепорт скасовано"),
    f"{M}.totem_short": ("The totem has too little charge", "В тотеме мало заряда", "У тотемі замало заряду"),
    f"{M}.totem_gone": ("The idol of this totem is gone", "Идола этого тотема больше нет", "Ідола цього тотема більше немає"),
}
