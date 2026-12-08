"""Day 5: find every number a fancy microwave can display in a few button presses."""
# https://adventofcode.com/2026/day/5
#
# Think of this one as exploring a map of states: every screen value is a
# place, and every button is a road to another value. Breadth-first search
# visits everything one press away, then two, and so on. Part 1 stops after
# three rounds; part 2 keeps going until nothing new turns up.
# https://en.wikipedia.org/wiki/Breadth-first_search
#
# Cost: each value is pressed onward only once, so the work is the number of
# reachable values times the number of buttons. Part 2's four-digit screen
# caps that at 10,000 values.

from dataclasses import dataclass
from typing import TypeAlias

from lib import run


# One microwave button. Each kind carries only the numbers that button needs.
@dataclass(frozen=True)
class Append:  # [A] write A after the current digits
    number: int


@dataclass(frozen=True)
class Multiply:  # [*A] multiply by A
    factor: int


@dataclass(frozen=True)
class Divide:  # [/A] divide by A, rounding down
    divisor: int


# [A->B] replace every A in the digits with B. Kept as text because the
# replacement works on the digits as written, not on the number's value.
@dataclass(frozen=True)
class Replace:
    old: str
    new: str


@dataclass(frozen=True)
class Octal:  # [oct] rewrite the value in base 8, then read those digits as decimal
    pass


@dataclass(frozen=True)
class Backspace:  # [bksp] remove the rightmost digit
    pass


Button: TypeAlias = Append | Multiply | Divide | Replace | Octal | Backspace

# Each day's problem has three general steps:
# read(path) -> text
# parse(text) -> Data type
# solve(Data type) -> Answer type
Data: TypeAlias = list[Button]
Answer: TypeAlias = int

# Part 2's screen shows at most four digits.
MAX_SCREEN_VALUE = 9999


def press(button: Button, value: int, max_value: int | None) -> int:
    """What the screen shows after pressing one button.

    With a max_value, a press that would go past it does nothing.
    """
    # int() reads a run of digits back as a number; leading zeros are fine ("03" is 3).
    match button:
        case Append(number):
            # Writing 3 after 0 gives "03", which reads back as 3: the puzzle's
            # "a displayed 0 is replaced" rule needs no special case.
            pressed = int(f"{value}{number}")
        case Multiply(factor):
            pressed = value * factor
        case Divide(divisor):
            pressed = value // divisor  # Floor division rounds down.
        case Replace(old, new):
            pressed = int(str(value).replace(old, new))
        case Octal():
            pressed = int(f"{value:o}")  # :o formats in base 8.
        case Backspace():
            pressed = value // 10  # A single digit becomes 0.
    if max_value is not None and pressed > max_value:
        return value  # Too big for the screen: the button has no effect.
    return pressed


def reachable_values(
    buttons: list[Button], max_presses: int | None, max_value: int | None
) -> set[int]:
    """Every value the screen can show, starting from 0.

    max_presses of None means any number of presses; max_value of None means
    the screen has no size limit.
    """
    reachable = {0}
    # The values first reached by the previous round of presses.
    newest = [0]
    rounds = 0
    # Stop when a round finds nothing new, or when the presses run out.
    while newest and rounds != max_presses:
        rounds += 1
        found = []
        for value in newest:
            for button in buttons:
                next_value = press(button, value, max_value)
                # Values seen before were already pressed onward in an earlier round.
                if next_value not in reachable:
                    reachable.add(next_value)
                    found.append(next_value)
        newest = found
    return reachable


# Turn one label such as "*9" or "1->9" (brackets already removed) into a Button.
def parse_button(label: str) -> Button:
    if label == "oct":
        return Octal()
    if label == "bksp":
        return Backspace()
    if label.startswith("*"):
        return Multiply(int(label[1:]))
    if label.startswith("/"):
        divisor = int(label[1:])
        if divisor == 0:
            raise ValueError("A divide button cannot divide by zero")
        return Divide(divisor)
    if "->" in label:
        old, new = label.split("->", maxsplit=1)
        # Convert both sides only to check that they are numbers.
        int(old)
        int(new)
        return Replace(old, new)
    return Append(int(label))


# Turn file text into buttons: labels in square brackets, separated by spaces.
def parse(text: str) -> Data:
    data: Data = []
    for token in text.split():
        if not (token.startswith("[") and token.endswith("]")):
            raise ValueError(f"Expected a button in brackets: {token}")
        data.append(parse_button(token[1:-1]))
    return data


# Sum every distinct value reachable in at most three presses.
def part1(buttons: Data) -> Answer:
    return sum(reachable_values(buttons, 3, None))


# Sum every distinct value reachable in any number of presses on a four-digit screen.
def part2(buttons: Data) -> Answer:
    return sum(reachable_values(buttons, None, MAX_SCREEN_VALUE))


def main() -> None:
    run("data/day05.txt", parse, part1, part2)


if __name__ == "__main__":
    main()
else:
    import unittest

    class Day05Samples(unittest.TestCase):
        def test_part1_sample(self) -> None:
            text = "[9] [*9] [/2] [1->9] [oct] [bksp]"
            data = parse(text)
            answer = part1(data)
            self.assertEqual(answer, 4268)

        def test_part1_button_examples(self) -> None:
            # (button, value before, value after), from the puzzle's button descriptions.
            examples = [
                ("3", 0, 3),
                ("3", 3, 33),
                ("*11", 0, 0),
                ("*11", 123, 1353),
                ("/7", 118, 16),
                ("/7", 16, 2),
                ("1->8", 101, 808),
                ("0->8", 0, 8),
                ("oct", 123, 173),
                ("oct", 173, 255),
                ("bksp", 26, 2),
                ("bksp", 2, 0),
                ("bksp", 0, 0),
            ]
            for label, before, after in examples:
                with self.subTest(button=label, before=before):
                    button = parse_button(label)
                    self.assertEqual(press(button, before, None), after)

        def test_part2_sample(self) -> None:
            text = "[9] [*9] [/2] [1->9] [oct] [bksp]"
            data = parse(text)
            answer = part2(data)
            self.assertEqual(answer, 35332647)

        def test_part2_screen_limit_examples(self) -> None:
            # A press that would need more than four digits leaves the value alone.
            examples = [("*2", 4096, 8192), ("*2", 8192, 8192)]
            for label, before, after in examples:
                with self.subTest(button=label, before=before):
                    button = parse_button(label)
                    pressed = press(button, before, MAX_SCREEN_VALUE)
                    self.assertEqual(pressed, after)
