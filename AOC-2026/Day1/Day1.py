

import file_reader

input_list=file_reader.input_reader()

input_dict = {}

max_freq = 0

for item in input_list:
    input_dict[item] = input_dict.get(item, 0) + 1

    if input_dict[item] > max_freq:
        max_freq = input_dict[item]
        
top_three = sorted(input_dict.items(), key=lambda item: item[1], reverse=True)[:3]

prod = 1

for key, value in top_three:
    prod *= int(key)

print(prod)

# That's the right answer! You are one gold star closer to collecting the present supplies.

## Part 2

bottom_three = sorted(input_dict.items(), key=lambda item: item[1], reverse=False)[:3]

prod = 1

for key, value in bottom_three:
    prod *= int(key)

print(prod)