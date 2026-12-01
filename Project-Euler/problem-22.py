with open("txts/0022_names.txt", "r") as file:
    names = file.read().replace('"', "").split(",")

names.sort()

total = 0
for i, name in enumerate(names, start=1):
    name_value = sum(ord(char) - ord('A') + 1 for char in name)
    total += i * name_value

print(total)