File Mogger - FMog
FMog is a random file generator.
---

# TODO:
1. Content strategies
2. Improved error handling
3. Handle file constrains maxes (components number, component bytes, total component size)
4. Handle param constrains maxes (file size)
5. Add ability to set a config for max values
6. Add overwrite option and policy


# Usage
## Arguments:
- filepath with a file. File can or can not exist. If it does not we should create one, if it is - overwrite.
File extension is part of this argument.
- memory unit. Bytes, KBytes, MBytes, GBytes. Don't think more is needed right now.
- file size. Just a float number with precision .00, supposoudly with a MAX cap.
- strategy. A strategy on how to fill a file with it's content

## Constains
- The tool is single threaded. No plans on chaning that.
- File path limitations to mitigate DoS attacks.
- Continous added support for different usable file extensions.

