#perfect == when sum of divisors without itself == number
#deficient is less
# abundant is more 

abundant_numbers = []
# 1,2,3
for values in range(4,28124):

    sum = 0
    for x in range(1,values/2+1):
        