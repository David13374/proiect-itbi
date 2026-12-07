Scrieti un serviciu DNS care ascultă pe 127.0.0.1, pe un port configurabil, si primeste interogări UDP cu o singură întrebare.
• Lista de blocare se citeste dintr-un fisier, câte un domeniu pe linie. Fiecare intrare acoperă domeniul si subdomeniile sale, indiferent de majuscule sau de punctul final.
• Serviciul răspunde cu REFUSED pentru un domeniu blocat. Celelalte cereri sunt trimise resolverului configurat, iar răspunsul lui este transmis clientului.
• Dacă timpul de asteptare expiră, serviciul răspunde cu SERVFAIL.