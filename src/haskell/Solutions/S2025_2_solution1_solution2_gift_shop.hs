module Solutions.S2025_2_solution1_solution2_gift_shop (solution) where

filePath :: String
filePath = "src/data/2025_2_solution1_solution2_gift_shop.txt"

solution :: IO ()
solution = do
    text <- readFile filePath
    processRows (tokenize ',' text) 0

processRows :: [String] -> Integer -> IO ()
processRows [] total = putStrLn ("Sum: " ++ show total)
processRows (row : rest) total =
    case tokenize '-' row of
        (startText : endText : _) ->
            let start = parseUnsigned startText
                end = parseUnsigned endText
                invalidIds = filter (isRepeatingPattern . show) [start .. end]
            in do
                mapM_ print invalidIds
                processRows rest (total + sum invalidIds)
        _ -> processRows rest total

tokenize :: Char -> String -> [String]
tokenize separator text = filter (not . null) (splitOn separator text)

splitOn :: Char -> String -> [String]
splitOn separator text =
    case break (== separator) text of
        (part, []) -> [part]
        (part, _ : rest) -> part : splitOn separator rest

parseUnsigned :: String -> Integer
parseUnsigned text =
    case reads text of
        [(value, "")] -> value
        _ -> 0

isRepeatingPattern :: String -> Bool
isRepeatingPattern s =
    let n = length s
    in n > 1 && any isRotation [1 .. n - 1]
  where
    isRotation offset =
        let (prefix, suffix) = splitAt offset s
        in suffix ++ prefix == s
