# Back matter. Checking notation, equations, and provenance

The surviving [print scan](https://djvu.online/file/FBEJhQ3t6pCzZ) puts **Volume II’s** notation guide at p. 516, equation digest at p. 523, and subject index at p. 537. The extended contents also print Volume I’s outline. Its page numbers and appendices are not part of this volume’s back matter. Chapters have their own exercises and literature lists; consult those where a model or measurement is introduced rather than assuming there is a single bibliography here.

## Use the notation guide to confirm the observation boundary

Start with the glossary, then follow its typical page references back to the definition. Symbols compared across chapters can refer to different observation epochs, units, and conditioning events. For instance, an item count at the arrival epoch is not necessarily the same random variable as a count sampled at a random clock instant. Before reusing a number, write what event was sampled, what items it included, and which discipline governs the queue.

## Use the equation digest as a map, not as a list of interchangeable recipes

The digest groups equations and points back into the text. Before transcribing a formula into code, write its assumptions and verify units and a limiting case. Suppose a model gives mean system time 0.25 s at an admitted rate of 20 jobs/s. Little’s identity implies 5 jobs on average inside that same boundary. If its mean service is 0.10 s, the mean waiting time is 0.15 s and the corresponding mean queue occupancy is 3 jobs. These are distinct checks; a formula that mixes the queue length with the total residence time will fail one of them.

## Use the index to trace one question across models and practice

The index is useful when an idea occurs as both a model and an observation. Look up scheduling discipline when considering response time by job size, and trace queueing delay through the theory primer, network analysis, and observed aggregate behavior. Keep the historical terms if they lead to the original page, but restate current experiment definitions in your own variables.

## Review question

**Q.** What do you do when two formulas disagree for what seems like the same quantity?  
**A.** Compare the sampling epochs, conditioning, units, admission boundary, policy and stability conditions. Then check them on an example satisfying both sets of assumptions before declaring a contradiction.
