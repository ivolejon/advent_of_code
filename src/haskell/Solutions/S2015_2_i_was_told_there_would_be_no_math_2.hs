module Solutions.S2015_2_i_was_told_there_would_be_no_math_2 (solution) where

import Data.Char (ord)
import Data.List (sort)

data_path :: FilePath
data_path = "src/data/2015_2_i_was_told_there_would_be_no_math.txt"

splitOn :: Char -> String -> [String]
splitOn c s =
    case break (== c) s of
        (part, []) -> [part]
        (part, _ : rest) -> part : splitOn c rest

readDim :: String -> Integer
readDim = foldl (\acc ch -> acc * 10 + toInteger (ord ch - ord '0')) 0

parseDims :: String -> (Integer, Integer, Integer)
parseDims row =
    case map readDim (splitOn 'x' row) of
        [a, b, c] -> (a, b, c)
        _ -> error ("Invalid format: " ++ row)

ribbonLength :: (Integer, Integer, Integer) -> Integer
ribbonLength (a, b, c) =
    case sort [a, b, c] of
        (d0 : d1 : d2 : _) ->
            let ribbon = (d0 + d0) + (d1 + d1)
                bow = d0 * d1 * d2
            in ribbon + bow
        _ -> error "unreachable"

solution :: IO ()
solution = do
    contents <- readFile data_path
    let rows = filter (not . null) (lines contents)
    lengths <- mapM processRow rows
    putStrLn ("Total length of ribbon: " ++ show (sum lengths))
  where
    processRow row = do
        let lengthValue = ribbonLength (parseDims row)
        putStrLn (row ++ ": " ++ show lengthValue)
        return lengthValue
