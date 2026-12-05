def press(display, button):
    if button == "oct":
        return int(oct(display)[2:])
    if button == "bksp":
        return display // 10
    if button.startswith("*"):
        return display * int(button[1:])
    if button.startswith("/"):
        return display // int(button[1:])
    if "->" in button:
        a, b = button.split("->")
        return int(str(display).replace(a, b))

    return int(str(display) + button)


def solve(buttons, max_presses=None, limit=None):
    visited = {0}
    current = {0}
    depth = 0

    while current:
        if max_presses is not None and depth >= max_presses:
            break

        next_values = set()

        for display in current:
            for button in buttons:
                value = press(display, button)

                if limit is not None and value > limit:
                    continue

                if value not in visited:
                    visited.add(value)
                    next_values.add(value)

        current = next_values
        depth += 1

    return sum(visited)


with open("input.txt") as f:
    buttons = [item[1:-1] for item in f.read().split()]

print("p1:", solve(buttons, max_presses=3))
print("p2:", solve(buttons, limit=9999))
