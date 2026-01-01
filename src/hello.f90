subroutine foo() bind(C)
   print *, 'hello from fortran'
end subroutine

function bar() bind(C) result(i)
  integer(4) :: i
  i = 5
end function
