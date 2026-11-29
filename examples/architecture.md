# The Architecture of the plainstep Linter

## Function

The plainstep linter examines a text and finds the parts of the text that do not obey the rules of ASD-STE100. The linter does not use artificial intelligence. It uses a dictionary, a set of patterns, and the word count rules of the specification. Thus, the linter always gives the same result for the same text.

The linter cannot make sure that a text obeys all the rules of STE. Some rules are about the meaning of a text. A person must examine the text for these rules.

## Data flow

The linter does the steps that follow for each file:

1. It reads the file and finds the prose blocks. In a Markdown file, it ignores code blocks, inline code, and links.
2. It divides each block into tokens. A token is a word, a number, a unit of measurement, or a punctuation mark.
3. It divides the tokens into sentences and paragraphs. It also counts the words in each sentence.
4. It sends each sentence and each paragraph to each rule.
5. It calculates the line number and the column number of each offense.
6. It writes the offenses in text format or in JSON format.

## The dictionary

The dictionary has 2197 entries. Each entry has a word, a part of speech, and a flag that shows if the word is approved. An entry for a word that is not approved also has the approved alternatives.

A tool reads the dictionary from the PDF file of the specification. This tool uses the position of each word on the page to find the four columns of the dictionary. The tool writes the data to a TSV file. The compiler includes this file in the binary file of the linter.

## The part of speech of a word

Some words are approved as one part of speech only. For example, CHECK is an approved noun, but it is not an approved verb. The linter uses the words near the word to find its part of speech. If "a", "an" or "the" is before the word, the word is a noun. If the word is at the start of an instruction and an object follows it, the word is a verb.

## Tests

The tests use a set of sentence pairs. Each pair has a correct text and an incorrect text for one rule. The linter must find no offenses in each correct text. It must find the applicable rule in each incorrect text.
